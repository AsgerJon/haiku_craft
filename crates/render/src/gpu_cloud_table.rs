//! GpuCloudTable: the tables of the map of the clouds of one world on the
//! GPU (R587, R710).
//!
//! The passes of the clouds and of the rain read all three, and the land
//! and the drops ask the first one where it is about to rain. They are
//! uploaded once for a world.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::cloud_map::CloudMap;
use crate::gpu_device::GpuDevice;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The format of the cells and of the lumps with the bytes of a cell in it:
/// the strength and the readiness, read as whole numbers.
const PAIR_FORMAT: (wgpu::TextureFormat, usize) =
  (wgpu::TextureFormat::Rg8Uint, 2);

/// The format of the haze with the bytes of a cell in it, read as a whole
/// number.
const HAZE_FORMAT: (wgpu::TextureFormat, usize) =
  (wgpu::TextureFormat::R8Uint, 1);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The three tables of a `CloudMap` as textures (R710).
#[derive(Debug)]
pub(crate) struct GpuCloudTable {
  /// The seed of the world whose map this is, or None for the empty table
  /// that is bound before the first world with clouds.
  seed: Option<i64>,
  /// The strength and the readiness of each cell.
  strengths: wgpu::TextureView,
  /// The most of both in each lump.
  lumps: wgpu::TextureView,
  /// The haze.
  haze: wgpu::TextureView,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuCloudTable {
  /// The tables of `map`, uploaded to `gpu`.
  pub(crate) fn of(gpu: &GpuDevice, map: &CloudMap) -> GpuCloudTable {
    GpuCloudTable::upload(gpu, Some(map.seed()), map.tables())
  }

  /// Tables of one cell each, with nothing in them, for the bind groups of a
  /// frame before the first world with clouds.
  pub(crate) fn empty(gpu: &GpuDevice) -> GpuCloudTable {
    let (pair, haze): (&[u8], &[u8]) = (&[0, 0], &[0]);
    let tables = [(pair, 1), (pair, 1), (haze, 1)];
    GpuCloudTable::upload(gpu, None, tables)
  }

  /// The seed of the world whose map this is, or None for the empty table.
  pub(crate) fn seed(&self) -> Option<i64> {
    self.seed
  }

  /// The table of the cells, for a bind group.
  pub(crate) fn strengths(&self) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::TextureView(&self.strengths)
  }

  /// The table of the lumps, for a bind group.
  pub(crate) fn lumps(&self) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::TextureView(&self.lumps)
  }

  /// The table of the haze, for a bind group.
  pub(crate) fn haze(&self) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::TextureView(&self.haze)
  }

  /// New textures on `gpu` with `tables` in them: the cells, the lumps and
  /// the haze, each with the cells along its side.
  fn upload(
    gpu: &GpuDevice,
    seed: Option<i64>,
    tables: [(&[u8], usize); 3],
  ) -> GpuCloudTable {
    let [cells, lumps, haze] = tables;
    GpuCloudTable {
      seed,
      strengths: upload_table(gpu, cells, PAIR_FORMAT),
      lumps: upload_table(gpu, lumps, PAIR_FORMAT),
      haze: upload_table(gpu, haze, HAZE_FORMAT),
    }
  }
}

/// A view of a new texture that holds `table`, its bytes, row by row, with
/// the cells along its side, in `format`, a format with the bytes of a cell.
///
/// # Panics
///
/// When the bytes are not those of so many cells.
fn upload_table(
  gpu: &GpuDevice,
  table: (&[u8], usize),
  format: (wgpu::TextureFormat, usize),
) -> wgpu::TextureView {
  let (bytes, cells) = table;
  let (format, width) = format;
  assert_eq!(bytes.len(), cells * cells * width, "a square table");
  let side = cells as u32;
  let extent = wgpu::Extent3d {
    width: side,
    height: side,
    depth_or_array_layers: 1,
  };
  let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
    label: Some("cloud table"),
    size: extent,
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format,
    usage: wgpu::TextureUsages::TEXTURE_BINDING
      | wgpu::TextureUsages::COPY_DST,
    view_formats: &[],
  });
  gpu.queue.write_texture(
    wgpu::TexelCopyTextureInfo {
      texture: &texture,
      mip_level: 0,
      origin: wgpu::Origin3d::ZERO,
      aspect: wgpu::TextureAspect::All,
    },
    bytes,
    wgpu::TexelCopyBufferLayout {
      offset: 0,
      bytes_per_row: Some(side * width as u32),
      rows_per_image: Some(side),
    },
    extent,
  );
  texture.create_view(&wgpu::TextureViewDescriptor::default())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_the_formats_hold_the_bytes_of_the_tables() {
    let sizes = CloudMap::title()
      .tables()
      .map(|(bytes, side)| bytes.len() / (side * side));
    let [pair, _, haze] = sizes;
    assert_eq!(sizes[1], pair);
    assert_eq!((pair, haze), (PAIR_FORMAT.1, HAZE_FORMAT.1));
  }
}
