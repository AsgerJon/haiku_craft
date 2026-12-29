//! GpuSections: the faces of the section meshes on the GPU.
//!
//! The faces of all sections lie in a few large vertex buffers, the pages
//! (R583). A section is a range of units in one of them, for as long as
//! its `MeshRange` lives, whether it is drawn or not: a section that goes
//! back to a level of detail it had uploads nothing. A page more is made
//! when no page has room, which moves nothing that is there, and a page
//! that emptied is given back.
//!
//! One index list serves every section, since a face is always the
//! corners 0, 1, 2 and 0, 2, 3. Only a mesh whose translucent faces must go
//! from the back to the front has a list of its own for them, behind its
//! faces in the page (R684). The place and the fade of the visible
//! sections are written once a frame, one instance for each, so a layer of
//! a section is one draw call, with nothing bound in between while the
//! sections lie in one page.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::RenderLayer;
use haiku_core::Vec3;

use crate::clear_faces::ClearFaces;
use crate::cloud_sky::over_clouds;
use crate::face_order::FaceOrder;
use crate::gpu_frame::{from_eye, push_floats};
use crate::gpu_grow_buffer::GpuGrowBuffer;
use crate::gpu_page::{GpuPage, UNIT_BYTES};
use crate::mesh_place::MeshPlace;
use crate::mesh_range::{MeshRange, ReturnedPlaces, RETURNED_MESSAGE};
use crate::packed_faces::{PackedFaces, FACE_BYTES, FACE_CORNERS};
use crate::section_mesh::layer_index;
use crate::visible_terrain::VisibleTerrain;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of one instance: the corner of the section from the eye and
/// its fade, each four bytes.
pub(crate) const INSTANCE_BYTES: u64 = 16;

/// The corners that the two triangles of a face take, in the order of
/// `PackedFaces` (structural, R583).
const FACE_INDICES: [u32; 6] = [0, 1, 2, 0, 2, 3];

/// The bytes of one index.
const INDEX_BYTES: u64 = 4;

/// The bytes of one face in the list of a mesh.
const LISTED_FACE_BYTES: u64 = FACE_INDICES.len() as u64 * INDEX_BYTES;

/// The translucent faces after which a frame puts no further mesh in order
/// (APPROX, own tunable, R684). The nearest meshes come first, and the rest
/// keeps the order of a cell that the eye has just left for a frame or more,
/// which shows in the few cells of glass before other glass between the two.
/// Below it a frame sorts and writes some 100 KB at the most, and one mesh
/// more, however large that one is.
const SORTED_FACES: usize = 4096;

/// The fewest faces the index list is made for (own tunable, R583). Most
/// sections have fewer. The list doubles when a section has more.
const MIN_INDEX_FACES: u32 = 4096;

/// The slot of the vertex buffer that holds the faces.
const FACE_SLOT: u32 = 0;

/// The slot of the vertex buffer that holds the instances.
const INSTANCE_SLOT: u32 = 1;

/// The panic message when a mesh names a page that is not there, a broken
/// invariant of `GpuSections`. Own text, R583.
const PAGE_MESSAGE: &str = "a page is held while a mesh lies in it";

/// The panic message when a mesh names an order that is not there, a broken
/// invariant of `GpuSections`. Own text, R684.
const ORDER_MESSAGE: &str = "an order is held while its mesh lies in a page";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pages with the faces of every section mesh, the index list they
/// share, and the instances of the frame (R583).
#[derive(Debug)]
pub(crate) struct GpuSections {
  /// The pages. A page that was given back leaves its place to the next
  /// one, since the meshes name their page by its place.
  pages: Vec<Option<GpuPage>>,
  /// The places of the meshes that were dropped since the last upload.
  returned: ReturnedPlaces,
  /// The indices of the first `index_faces` faces.
  indices: GpuGrowBuffer,
  /// The faces that `indices` holds the indices of.
  index_faces: u32,
  /// The orders of the translucent faces, by `MeshPlace::order` (R684).
  orders: Vec<Option<FaceOrder>>,
  /// The places in `orders` that wait for another mesh.
  free_orders: Vec<u32>,
  /// One instance for each section in view, in their order.
  instances: GpuGrowBuffer,
  /// The bytes of the instances, kept so that a frame allocates nothing.
  bytes: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuSections {
  /// The buffers with no section in them. The first page comes with the
  /// first mesh.
  pub(crate) fn new(device: &wgpu::Device) -> GpuSections {
    GpuSections {
      pages: Vec::new(),
      returned: ReturnedPlaces::default(),
      indices: GpuGrowBuffer::new(
        device,
        "section indices",
        wgpu::BufferUsages::INDEX,
      ),
      index_faces: 0,
      orders: Vec::new(),
      free_orders: Vec::new(),
      instances: GpuGrowBuffer::new(
        device,
        "section instances",
        wgpu::BufferUsages::VERTEX,
      ),
      bytes: Vec::new(),
    }
  }

  /// Puts `faces` on the GPU and returns the hold on them, or None when
  /// there are none.
  ///
  /// # Panics
  ///
  /// When a mesh has more faces than a page holds.
  pub(crate) fn upload(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    faces: &PackedFaces,
  ) -> Option<MeshRange> {
    let counts = faces.counts();
    let total: u32 = counts.iter().sum();
    if total == 0 {
      return None;
    }
    self.take_back();
    let units = units_of(total, faces.clear().map_or(0, ClearFaces::count));
    let (page, first) = self.find_room(device, units);
    let buffer = &self.pages[page].as_ref().expect(PAGE_MESSAGE).buffer;
    let offset = u64::from(first) * UNIT_BYTES;
    queue.write_buffer(buffer, offset, faces.bytes());
    self.fit_indices(device, queue, total);
    let order = faces.clear().map(|clear| self.keep_order(clear));
    let place = MeshPlace {
      page: u32::try_from(page).expect("there are fewer than 2^32 pages"),
      first,
      units,
      faces: counts,
      order,
    };
    Some(MeshRange::new(place, &self.returned))
  }

  /// Keeps the places `clear` of the translucent faces of a new mesh, whose
  /// list is written by the first frame that sees it (`write_orders`).
  /// Returns their place in `orders`.
  fn keep_order(&mut self, clear: &ClearFaces) -> u32 {
    let order = Some(FaceOrder::new(clear.clone()));
    if let Some(id) = self.free_orders.pop() {
      self.orders[id as usize] = order;
      return id;
    }
    self.orders.push(order);
    u32::try_from(self.orders.len() - 1)
      .expect("there are fewer than 2^32 meshes")
  }

  /// Frees the places of the meshes that were dropped, and gives back the
  /// pages that are empty now but for one, which waits for the next mesh.
  fn take_back(&mut self) {
    let mut returned = self.returned.lock().expect(RETURNED_MESSAGE);
    if returned.is_empty() {
      return;
    }
    for place in returned.drain(..) {
      let page = self.pages[place.page as usize].as_mut();
      let page = page.expect(PAGE_MESSAGE);
      page.room.give(place.first, place.units);
      if let Some(id) = place.order {
        self.orders[id as usize] = None;
        self.free_orders.push(id);
      }
    }
    let mut spare = false;
    for page in &mut self.pages {
      let empty = page.as_ref().is_some_and(|page| page.room.is_unused());
      if empty && spare {
        *page = None;
      }
      spare |= empty;
    }
  }

  /// Takes `units` units that follow each other, in the first page that
  /// has them or else in a new one. Returns the page and the first unit.
  /// The first pages fill up this way, and the last ones empty.
  fn find_room(
    &mut self,
    device: &wgpu::Device,
    units: u32,
  ) -> (usize, u32) {
    for (k, page) in self.pages.iter_mut().enumerate() {
      let first = page.as_mut().and_then(|page| page.room.take(units));
      if let Some(first) = first {
        return (k, first);
      }
    }
    let mut page = GpuPage::new(device);
    let first = page.room.take(units);
    let first = first.expect("a section mesh fits in an empty page");
    match self.pages.iter().position(Option::is_none) {
      Some(at) => {
        self.pages[at] = Some(page);
        (at, first)
      }
      None => {
        self.pages.push(Some(page));
        (self.pages.len() - 1, first)
      }
    }
  }

  /// Makes the index list long enough for a mesh of `faces` faces, so
  /// that any layer of it can be drawn.
  fn fit_indices(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    faces: u32,
  ) {
    if faces <= self.index_faces {
      return;
    }
    self.index_faces = faces.next_power_of_two().max(MIN_INDEX_FACES);
    let mut bytes = Vec::new();
    push_indices(&mut bytes, 0..self.index_faces);
    self.indices.write(device, queue, &bytes);
  }

  /// Writes the instances of the sections `seen` for an eye at `eye`.
  pub(crate) fn write_instances(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    seen: &VisibleTerrain,
    eye: Vec3,
  ) {
    self.bytes.clear();
    for section in &seen.sections {
      let [x, y, z] = from_eye(section.corner, eye);
      push_floats(&mut self.bytes, &[x, y, z, section.fade]);
    }
    self.instances.write(device, queue, &self.bytes);
  }

  /// Writes the lists of the meshes in `seen` whose translucent faces go in
  /// another order for an eye at `eye` than for the last one (R684).
  ///
  /// A mesh that is not in view keeps its list as it is. The faces
  /// themselves are not written again.
  pub(crate) fn write_orders(
    &mut self,
    queue: &wgpu::Queue,
    seen: &VisibleTerrain,
    eye: Vec3,
  ) {
    for (place, list) in renewed_lists(&mut self.orders, seen, eye) {
      self.bytes.clear();
      push_indices(&mut self.bytes, list);
      let page = self.pages[place.page as usize].as_ref();
      let buffer = &page.expect(PAGE_MESSAGE).buffer;
      queue.write_buffer(buffer, place.list_offset(), &self.bytes);
    }
  }

  /// Whether the translucent faces of the mesh at `place` are drawn by a
  /// list of its own (R684).
  fn is_listed(&self, place: &MeshPlace) -> bool {
    place.order.is_some_and(|id| {
      let order = self.orders[id as usize].as_ref();
      order.expect(ORDER_MESSAGE).is_listed()
    })
  }

  /// Draws `layer` of every section of `seen` that has it, front to back,
  /// or back to front for the translucent layer, whose faces go from the
  /// back to the front in a section too (R684). The pipeline of the layer
  /// and its bind groups are set, and `write_instances` and `write_orders`
  /// ran for `seen`.
  /// `over` leaves the sections on one side of the underside of the clouds
  /// (`over_clouds`, R587), and None draws both. Returns the draw calls
  /// issued.
  ///
  /// The pages are bound as the sections ask for them. A new mesh takes the
  /// first hole that it fits in, in any page, so after a long flight a part
  /// of the neighbours lie in different pages; large pages keep that part
  /// small (`PAGE_UNITS`). The order is not given up for fewer changes,
  /// since of two faces in one plane the first one drawn wins.
  pub(crate) fn draw(
    &self,
    pass: &mut wgpu::RenderPass<'_>,
    seen: &VisibleTerrain,
    layer: RenderLayer,
    over: Option<bool>,
  ) -> u32 {
    if self.index_faces == 0 {
      return 0;
    }
    pass.set_index_buffer(
      self.indices.buffer().slice(..),
      wgpu::IndexFormat::Uint32,
    );
    pass.set_vertex_buffer(
      INSTANCE_SLOT,
      self.instances.buffer().slice(..),
    );
    let count = match layer {
      RenderLayer::Solid | RenderLayer::Cutout => seen.sections.len(),
      RenderLayer::Translucent => seen.translucent.len(),
    };
    let mut bound: Option<u32> = None;
    // The page whose lists are bound in the place of the shared one.
    let mut listed: Option<u32> = None;
    let mut calls = 0;
    for turn in 0..count {
      let at = match layer {
        RenderLayer::Solid | RenderLayer::Cutout => turn,
        RenderLayer::Translucent => seen.translucent[turn],
      };
      let pos = seen.sections[at].pos;
      if over.is_some_and(|over| over_clouds(pos) != over) {
        continue;
      }
      // A section with nothing but a sign in it has no face.
      let Some(place) = seen.sections[at].place else {
        continue;
      };
      let (first, faces) = place.span(layer_index(layer));
      if faces == 0 {
        continue;
      }
      if bound != Some(place.page) {
        let page = self.pages[place.page as usize].as_ref();
        let buffer = &page.expect(PAGE_MESSAGE).buffer;
        pass.set_vertex_buffer(FACE_SLOT, buffer.slice(..));
        bound = Some(place.page);
      }
      let own = layer == RenderLayer::Translucent && self.is_listed(&place);
      let lists = own.then_some(place.page);
      if listed != lists {
        let buffer = if own {
          let page = self.pages[place.page as usize].as_ref();
          &page.expect(PAGE_MESSAGE).buffer
        } else {
          self.indices.buffer()
        };
        pass.set_index_buffer(buffer.slice(..), wgpu::IndexFormat::Uint32);
        listed = lists;
      }
      let start = if own {
        (place.list_offset() / INDEX_BYTES) as u32
      } else {
        0
      };
      let instance = at as u32;
      pass.draw_indexed(
        start..start + faces * FACE_INDICES.len() as u32,
        (first * FACE_CORNERS) as i32,
        instance..instance + 1,
      );
      calls += 1;
    }
    calls
  }
}

/// The units that a mesh of `faces` faces takes, of which `listed` have a
/// list of their own behind them (R684).
fn units_of(faces: u32, listed: u32) -> u32 {
  let bytes = u64::from(faces) * FACE_BYTES
    + u64::from(listed) * LISTED_FACE_BYTES;
  u32::try_from(bytes.div_ceil(UNIT_BYTES))
    .expect("a mesh has fewer than 2^32 units")
}

/// Appends the indices of `faces` to `out`, in their order.
fn push_indices(out: &mut Vec<u8>, faces: impl IntoIterator<Item = u32>) {
  for face in faces {
    for corner in FACE_INDICES {
      out.extend_from_slice(&(face * FACE_CORNERS + corner).to_le_bytes());
    }
  }
}

/// The meshes in `seen` whose translucent faces need a new list for an eye
/// at `eye`, each with the list, and notes in `orders` that they have it
/// (R684).
///
/// The nearest sections come first, and the walk ends when `SORTED_FACES`
/// faces are sorted. A mesh whose list is still right costs the comparison
/// of the eye's cell.
fn renewed_lists(
  orders: &mut [Option<FaceOrder>],
  seen: &VisibleTerrain,
  eye: Vec3,
) -> Vec<(MeshPlace, Vec<u32>)> {
  let mut out = Vec::new();
  let mut sorted = 0;
  for &at in seen.translucent.iter().rev() {
    let section = &seen.sections[at];
    let Some(place) = section.place else {
      continue;
    };
    let Some(id) = place.order else {
      continue;
    };
    let order = orders[id as usize].as_mut().expect(ORDER_MESSAGE);
    let Some(list) = order.renewed(section.corner, eye) else {
      continue;
    };
    sorted += list.len();
    out.push((place, list));
    if sorted >= SORTED_FACES {
      break;
    }
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::clear_faces::two_planes;
  use crate::lod::Lod;
  use crate::mesh_place::UNIT_FACES;
  use crate::renderer::section_origin;
  use crate::visible_section::VisibleSection;
  use haiku_core::SectionPos;

  /// The indices of `faces` as `push_indices` writes them.
  fn indices_of(faces: &[u32]) -> Vec<u32> {
    let mut bytes = Vec::new();
    push_indices(&mut bytes, faces.iter().copied());
    let (words, rest) = bytes.as_chunks::<4>();
    assert!(rest.is_empty());
    words.iter().map(|word| u32::from_le_bytes(*word)).collect()
  }

  /// A row of `count` sections along x whose meshes have `each` faces in
  /// each of two planes, with the orders of their faces. The eye of the
  /// frame is to the west of them, so the first one is the nearest.
  fn row(
    count: usize,
    each: usize,
  ) -> (Vec<Option<FaceOrder>>, VisibleTerrain) {
    let mut seen = VisibleTerrain::default();
    let mut orders = Vec::new();
    for k in 0..count {
      let faces = ClearFaces::of(&two_planes(each), Lod::Near);
      let faces = faces.expect("they lie in two planes");
      let listed = faces.count();
      orders.push(Some(FaceOrder::new(faces)));
      let pos = SectionPos {
        x: k as i32,
        y: 0,
        z: 0,
      };
      seen.sections.push(VisibleSection {
        id: k,
        layer: 0,
        pos,
        corner: section_origin(pos),
        fade: 1.0,
        place: Some(MeshPlace {
          page: 0,
          first: 0,
          units: units_of(listed, listed),
          faces: [0, 0, listed],
          order: Some(k as u32),
        }),
      });
      seen.translucent.insert(0, k);
    }
    (orders, seen)
  }

  /// The sections of `seen` for which there is a new list, by their number.
  fn renewed(
    orders: &mut [Option<FaceOrder>],
    seen: &VisibleTerrain,
    eye: Vec3,
  ) -> Vec<Option<u32>> {
    let lists = renewed_lists(orders, seen, eye);
    lists.iter().map(|(place, _)| place.order).collect()
  }

  #[test]
  fn r583_the_index_list_splits_each_face_in_two() {
    let indices = indices_of(&[0, 1]);
    assert_eq!(indices, vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
  }

  #[test]
  fn r684_a_list_names_the_corners_of_its_faces_in_their_order() {
    let indices = indices_of(&[2, 0]);
    assert_eq!(indices, vec![8, 9, 10, 8, 10, 11, 0, 1, 2, 0, 2, 3]);
    assert_eq!(LISTED_FACE_BYTES, 24);
  }

  #[test]
  fn r684_a_mesh_has_room_for_its_list_behind_its_faces() {
    // Without a list a mesh takes what it took before.
    for faces in [1_u32, 16, 17, 5000] {
      assert_eq!(units_of(faces, 0), faces.div_ceil(UNIT_FACES));
    }
    for (faces, listed) in [(16, 1), (12, 12), (900, 256), (7, 7)] {
      let place = MeshPlace {
        page: 0,
        first: 5,
        units: units_of(faces, listed),
        faces: [faces - listed, 0, listed],
        order: Some(0),
      };
      let end = place.list_offset() + u64::from(listed) * LISTED_FACE_BYTES;
      let room = u64::from(place.first + place.units) * UNIT_BYTES;
      assert!(end <= room, "{faces} faces, {listed} in a list");
      assert_eq!(place.list_offset() % INDEX_BYTES, 0);
    }
  }

  #[test]
  fn r684_only_a_mesh_whose_order_changed_is_written() {
    let (mut orders, seen) = row(3, 2);
    let west = Vec3::new(-20.0, 12.0, 8.0);
    let first = renewed(&mut orders, &seen, west);
    assert_eq!(first, vec![Some(0), Some(1), Some(2)], "nearest first");
    assert_eq!(renewed(&mut orders, &seen, west), vec![]);
    // Along the row, but over the faces and before each section.
    let on = west + Vec3::new(15.0, 60.0, 0.0);
    assert_eq!(renewed(&mut orders, &seen, on), vec![]);
    // Into the first section, then under all of them.
    let inside = Vec3::new(0.5, 12.0, 8.0);
    assert_eq!(renewed(&mut orders, &seen, inside), vec![Some(0)]);
    let under = Vec3::new(0.5, -3.0, 8.0);
    assert_eq!(renewed(&mut orders, &seen, under).len(), 3);
  }

  #[test]
  fn r684_a_frame_sorts_no_more_than_its_share() {
    // Two meshes fill the share of a frame.
    let (mut orders, seen) = row(5, SORTED_FACES / 4);
    let eye = Vec3::new(-20.0, 12.0, 8.0);
    let turns: [Vec<Option<u32>>; 4] = [
      vec![Some(0), Some(1)],
      vec![Some(2), Some(3)],
      vec![Some(4)],
      vec![],
    ];
    for turn in turns {
      assert_eq!(renewed(&mut orders, &seen, eye), turn);
    }
    // One mesh that is larger than the share is sorted all the same.
    let (mut orders, seen) = row(2, SORTED_FACES);
    assert_eq!(renewed(&mut orders, &seen, eye), vec![Some(0)]);
    assert_eq!(renewed(&mut orders, &seen, eye), vec![Some(1)]);
  }

  #[test]
  fn r583_a_section_is_placed_from_the_eye() {
    // So far out single precision goes in steps of two blocks, and the
    // place is still exact.
    let pos = SectionPos {
      x: 1_800_000,
      y: -4,
      z: -3,
    };
    let eye = Vec3::new(28_800_001.25, -60.0, -40.5);
    let corner = section_origin(pos);
    assert_eq!(from_eye(corner, eye), [-1.25, -4.0, -7.5]);
  }
}
