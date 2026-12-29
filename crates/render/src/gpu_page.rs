//! GpuPage: one large vertex buffer that many section meshes share.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::mesh_place::UNIT_FACES;
use crate::packed_faces::FACE_BYTES;
use crate::range_allocator::RangeAllocator;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of one unit of a page.
pub(crate) const UNIT_BYTES: u64 = UNIT_FACES as u64 * FACE_BYTES;

/// The units of one page. APPROX: our own choice, 120 MiB. A device gives
/// buffers of 256 MiB at the least (`wgpu::Limits`), a section full of
/// blocks of ten boxes each takes a sixth of a page, and a world of 32
/// chunks fills a few pages. The fewer they are, the less often the draws
/// of a frame go from one page to another and bind it
/// (`GpuSections::draw`). The smallest world pays for that with a whole
/// page of video memory.
pub(crate) const PAGE_UNITS: u32 = 96 * 1024;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A vertex buffer of `PAGE_UNITS` units and the units of it that are free
/// (R583). It is an index buffer too, for the lists of the translucent faces
/// that need an order, which lie behind the faces of their mesh (R684).
#[derive(Debug)]
pub(crate) struct GpuPage {
  /// The packed vertices of the meshes in the page, and their lists.
  pub(crate) buffer: wgpu::Buffer,
  /// The free units.
  pub(crate) room: RangeAllocator,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuPage {
  /// An empty page on `device`.
  pub(crate) fn new(device: &wgpu::Device) -> GpuPage {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("section page"),
      size: u64::from(PAGE_UNITS) * UNIT_BYTES,
      usage: wgpu::BufferUsages::VERTEX
        | wgpu::BufferUsages::INDEX
        | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    GpuPage {
      buffer,
      room: RangeAllocator::new(PAGE_UNITS),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::packed_faces::FACE_CORNERS;

  #[test]
  fn r583_a_page_is_a_buffer_that_every_device_gives() {
    let bytes = u64::from(PAGE_UNITS) * UNIT_BYTES;
    assert_eq!(bytes, 120 << 20);
    let limits = wgpu::Limits::default();
    assert!(bytes <= limits.max_buffer_size);
    // The first vertex of a draw is a signed number of 32 bits.
    let vertices = PAGE_UNITS * UNIT_FACES * FACE_CORNERS;
    assert!(i32::try_from(vertices).is_ok());
  }

  #[test]
  fn r583_six_sections_full_of_models_fit_in_a_page() {
    // 16 by 16 by 16 blocks of ten boxes with six faces each.
    let faces: u32 = 16 * 16 * 16 * 10 * 6;
    let mut room = RangeAllocator::new(PAGE_UNITS);
    for section in 0..6 {
      let first = room.take(faces.div_ceil(UNIT_FACES));
      assert!(first.is_some(), "no room for section {section}");
    }
  }
}
