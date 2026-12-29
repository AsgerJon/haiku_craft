//! GpuGrowBuffer: a GPU buffer rewritten every frame that grows when the
//! data outgrows it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The smallest capacity a buffer is created with, in bytes.
const MIN_CAPACITY: u64 = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A buffer with a capacity that doubles until a frame's data fits.
#[derive(Debug)]
pub(crate) struct GpuGrowBuffer {
  /// The buffer itself, `capacity` bytes long.
  buffer: wgpu::Buffer,
  /// The size of `buffer` in bytes.
  capacity: u64,
  /// How the buffer is bound: vertices, or a uniform block.
  usage: wgpu::BufferUsages,
  /// The label shown in GPU debuggers.
  label: &'static str,
  /// The bytes that `fill` packed last, kept for their room (R648).
  packed: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuGrowBuffer {
  /// An empty buffer with room for the minimum capacity.
  pub(crate) fn new(
    device: &wgpu::Device,
    label: &'static str,
    usage: wgpu::BufferUsages,
  ) -> GpuGrowBuffer {
    let buffer = create(device, label, usage, MIN_CAPACITY);
    GpuGrowBuffer {
      buffer,
      capacity: MIN_CAPACITY,
      usage,
      label,
      packed: Vec::new(),
    }
  }

  /// Writes the data of a frame, which `pack` appends to an empty list, at
  /// the start of the buffer, growing it first if needed. Returns the bytes
  /// written.
  ///
  /// The list keeps its room, so a frame allocates nothing once the list
  /// has grown (R648). It is for a vertex source, which is bound anew by
  /// each draw: whether the buffer was replaced is not told.
  pub(crate) fn fill(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pack: impl FnOnce(&mut Vec<u8>),
  ) -> usize {
    let mut packed = std::mem::take(&mut self.packed);
    packed.clear();
    pack(&mut packed);
    self.write(device, queue, &packed);
    let written = packed.len();
    self.packed = packed;
    written
  }

  /// Writes `bytes` at the start of the buffer, growing it first if
  /// needed.
  ///
  /// Returns true when the buffer was replaced, so any bind group that
  /// names it must be rebuilt.
  pub(crate) fn write(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    bytes: &[u8],
  ) -> bool {
    let needed = bytes.len() as u64;
    let mut replaced = false;
    if needed > self.capacity {
      self.capacity = needed.next_power_of_two().max(MIN_CAPACITY);
      self.buffer = create(device, self.label, self.usage, self.capacity);
      replaced = true;
    }
    if !bytes.is_empty() {
      queue.write_buffer(&self.buffer, 0, bytes);
    }
    replaced
  }

  /// The buffer, for binding or as a vertex source.
  pub(crate) fn buffer(&self) -> &wgpu::Buffer {
    &self.buffer
  }
}

/// A buffer of `size` bytes with `usage` plus copy destination.
fn create(
  device: &wgpu::Device,
  label: &'static str,
  usage: wgpu::BufferUsages,
  size: u64,
) -> wgpu::Buffer {
  device.create_buffer(&wgpu::BufferDescriptor {
    label: Some(label),
    size,
    usage: usage | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn capacity_grows_to_a_power_of_two_at_least_the_minimum() {
    assert_eq!(3000_u64.next_power_of_two().max(MIN_CAPACITY), 4096);
    assert_eq!(10_u64.next_power_of_two().max(MIN_CAPACITY), MIN_CAPACITY);
  }
}
