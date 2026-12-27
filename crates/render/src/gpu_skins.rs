//! GpuSkins: the skin sheet and the pipeline that draws skin faces.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::entity_model::EntityModel;
use crate::flat_batch::FlatBatch;
use crate::gpu_grow_buffer::GpuGrowBuffer;
use crate::gpu_layouts::GpuLayouts;
use crate::gpu_pipeline::{create_pipeline, PipelineDesc};
use crate::potion_look::tint_of;
use crate::skin_face::SkinFace;
use crate::skin_key::SkinKey;
use crate::skin_place::SkinPlace;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the skin shader.
const SHADER: &str = include_str!("shaders/skin.wgsl");

/// The bytes of one skin vertex: position, texel coordinate, texel
/// rectangle, light, overlay, and tint (R565).
pub(crate) const SKIN_VERTEX_BYTES: u64 = 68;

/// The vertex attributes of a skin vertex, in the order of `VertexIn` in
/// the shader.
const ATTRIBUTES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
  0 => Float32x3,
  1 => Float32x2,
  2 => Uint32x4,
  3 => Float32,
  4 => Float32x4,
  5 => Float32x3,
];

/// The bind group index of the skin sheet.
pub(crate) const SKIN_GROUP: u32 = 2;

/// The least width of the skin sheet in texels (own tunable). The sheet
/// widens when a picture is wider, or when the pictures do not fit the
/// device's largest texture at this width (see `fit_places`).
const SHEET_WIDTH: u32 = 1024;

/// The bytes of one skin vertex, as a length.
const VERTEX_BYTES: usize = SKIN_VERTEX_BYTES as usize;

/// The bytes of one face: its six vertices.
const FACE_BYTES: usize = FACE_VERTICES * VERTEX_BYTES;

/// The vertices of one face: two triangles.
const FACE_VERTICES: usize = 6;

/// The corner of a face that each of its six vertices takes: the
/// triangles top left, top right, bottom right and top left, bottom
/// right, bottom left, as the CPU path splits a texel quad.
const CORNER_ORDER: [usize; FACE_VERTICES] = [0, 1, 2, 0, 2, 3];

/// The largest colour channel value, 255.
const BYTE_MAX: f32 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The layout of a skin sheet: where each picture starts, in the order
/// the pictures were given, and the width and height of the sheet.
pub(crate) type SheetLayout = (Vec<(u32, u32)>, (u32, u32));

/// The pictures of the entity models on the GPU, and the pipeline that
/// draws the skin faces of a batch from them (lag stage 16).
///
/// Every picture lies in one sheet, so one draw call draws every face of
/// a batch. The sheet is rebuilt when the models' pictures change.
#[derive(Debug)]
pub(crate) struct GpuSkins {
  /// The pipeline: depth test and write, no blend, holes discarded.
  pipeline: wgpu::RenderPipeline,
  /// The layout of group 2, the sheet.
  layout: wgpu::BindGroupLayout,
  /// Group 2: the sheet.
  group: wgpu::BindGroup,
  /// Where each picture lies in the sheet.
  places: Vec<SkinPlace>,
  /// The revision of the models' pictures the sheet holds, or None before
  /// the first build.
  revision: Option<u64>,
  /// The vertices of the faces of the frame: the faces of the world
  /// batch, then the faces of the hand batch.
  verts: GpuGrowBuffer,
  /// The number of vertices `verts` holds for the world batch.
  world_vertices: u32,
  /// The number of vertices `verts` holds for the hand batch, which
  /// follow those of the world batch.
  hand_vertices: u32,
  /// The vertex bytes of the frame, kept between frames so that the
  /// frame allocates nothing once the buffer has grown.
  bytes: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuSkins {
  /// The pipeline on the shared `layouts`, with an empty sheet.
  pub(crate) fn new(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layouts: &GpuLayouts,
  ) -> GpuSkins {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("skin shader"),
      source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let layout =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("skins"),
        entries: &[wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float {
              filterable: false,
            },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: None,
        }],
      });
    let pipeline_layout =
      device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("skin layout"),
        bind_group_layouts: &[
          Some(&layouts.frame),
          Some(&layouts.draw),
          Some(&layout),
        ],
        immediate_size: 0,
      });
    let vertex = wgpu::VertexBufferLayout {
      array_stride: SKIN_VERTEX_BYTES,
      step_mode: wgpu::VertexStepMode::Vertex,
      attributes: &ATTRIBUTES,
    };
    let pipeline = create_pipeline(
      device,
      &PipelineDesc {
        label: "skin faces",
        layout: &pipeline_layout,
        module: &module,
        vertex_entry: "vs_main",
        fragment_entry: "fs_main",
        vertex,
        topology: wgpu::PrimitiveTopology::TriangleList,
        blend: None,
        depth_write: true,
        depth_compare: wgpu::CompareFunction::Greater,
      },
    );
    // One clear texel, so that the group exists before the first build.
    let group = upload_sheet(device, queue, &layout, (1, 1), &[0; 4]);
    let verts = GpuGrowBuffer::new(
      device,
      "skin vertices",
      wgpu::BufferUsages::VERTEX,
    );
    GpuSkins {
      pipeline,
      layout,
      group,
      places: Vec::new(),
      revision: None,
      verts,
      world_vertices: 0,
      hand_vertices: 0,
      bytes: Vec::new(),
    }
  }

  /// Rebuilds the sheet from the pictures of `models`, when they changed
  /// since the last build.
  ///
  /// # Panics
  ///
  /// When the pictures do not fit the largest texture of the device at
  /// any sheet width.
  pub(crate) fn sync(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    models: &EntityModel,
  ) {
    let revision = models.skin_revision();
    if self.revision == Some(revision) {
      return;
    }
    let keys = models.skin_keys();
    let sizes: Vec<(u32, u32)> =
      keys.iter().map(|&key| models.skin_size(key)).collect();
    let limit = device.limits().max_texture_dimension_2d;
    let (origins, (width, height)) =
      fit_places(&sizes, SHEET_WIDTH, limit).unwrap_or_else(|| {
        panic!(
          "the {} skin pictures do not fit a sheet of {limit} by {limit} \
           texels, the largest texture of the device",
          sizes.len()
        )
      });
    let mut bytes = vec![0_u8; width as usize * height as usize * 4];
    for ((&key, &(w, h)), &(ox, oy)) in keys.iter().zip(&sizes).zip(&origins)
    {
      for y in 0..h {
        for x in 0..w {
          let argb = models.skin_texel(key, x, y);
          let at = ((oy + y) as usize * width as usize + (ox + x) as usize)
            * 4;
          bytes[at] = (argb >> 16) as u8;
          bytes[at + 1] = (argb >> 8) as u8;
          bytes[at + 2] = argb as u8;
          bytes[at + 3] = (argb >> 24) as u8;
        }
      }
    }
    self.group =
      upload_sheet(device, queue, &self.layout, (width, height), &bytes);
    self.places = keys
      .into_iter()
      .zip(origins)
      .zip(sizes)
      .map(|((key, origin), size)| SkinPlace { key, origin, size })
      .collect();
    self.revision = Some(revision);
  }

  /// Writes the skin faces of the `world` batch and then of the `hand`
  /// batch, relative to `eye`, as the vertices of the frame. Returns the
  /// bytes written.
  ///
  /// # Panics
  ///
  /// When a face names a picture the sheet does not hold, which means
  /// `sync` was not called after the models changed, or when the texel
  /// rectangle of a face leaves its picture.
  pub(crate) fn write(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    (world, hand): (&FlatBatch, &FlatBatch),
    eye: Vec3,
  ) -> usize {
    let count = world.faces().len() + hand.faces().len();
    let mut bytes = std::mem::take(&mut self.bytes);
    bytes.clear();
    bytes.reserve(count * FACE_BYTES);
    // Faces come in runs of one picture, so the last place is kept.
    let mut last: Option<SkinPlace> = None;
    for face in world.faces().iter().chain(hand.faces()) {
      let place = match last {
        Some(place) if place.key == face.key => place,
        _ => {
          let place = self.place_of(face.key);
          last = Some(place);
          place
        }
      };
      assert!(
        place.holds(face.rect),
        "the texels {:?} of a face leave the {} by {} picture {:?}",
        face.rect,
        place.size.0,
        place.size.1,
        face.key
      );
      push_face(&mut bytes, face, place.origin, eye);
    }
    let vertices = |batch: &FlatBatch| {
      u32::try_from(batch.faces().len() * FACE_VERTICES)
        .expect("the skin vertex count fits in a u32")
    };
    self.world_vertices = vertices(world);
    self.hand_vertices = vertices(hand);
    self.verts.write(device, queue, &bytes);
    let written = bytes.len();
    self.bytes = bytes;
    written
  }

  /// Draws the faces of the world batch written for the frame. The frame
  /// group and the draw slot must be bound. Returns the draw calls
  /// issued, zero or one.
  pub(crate) fn draw_world(&self, pass: &mut wgpu::RenderPass<'_>) -> u32 {
    self.draw_range(pass, 0, self.world_vertices)
  }

  /// Draws the faces of the hand batch written for the frame, as
  /// `draw_world` draws those of the world batch.
  pub(crate) fn draw_hand(&self, pass: &mut wgpu::RenderPass<'_>) -> u32 {
    self.draw_range(pass, self.world_vertices, self.hand_vertices)
  }

  /// Draws `count` vertices from vertex `first`. Returns the draw calls
  /// issued, zero or one.
  fn draw_range(
    &self,
    pass: &mut wgpu::RenderPass<'_>,
    first: u32,
    count: u32,
  ) -> u32 {
    if count == 0 {
      return 0;
    }
    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(SKIN_GROUP, &self.group, &[]);
    pass.set_vertex_buffer(0, self.verts.buffer().slice(..));
    pass.draw(first..first + count, 0..1);
    1
  }

  /// The place of the picture of `key` in the sheet.
  fn place_of(&self, key: SkinKey) -> SkinPlace {
    self
      .places
      .iter()
      .find(|place| place.key == key)
      .copied()
      .unwrap_or_else(|| panic!("the skin sheet holds no picture {key:?}"))
  }
}

/// A sheet texture of `size` texels holding `bytes` (R, G, B, A per
/// texel), bound as group 2 of `layout`.
fn upload_sheet(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  layout: &wgpu::BindGroupLayout,
  size: (u32, u32),
  bytes: &[u8],
) -> wgpu::BindGroup {
  let extent = wgpu::Extent3d {
    width: size.0,
    height: size.1,
    depth_or_array_layers: 1,
  };
  let texture = device.create_texture(&wgpu::TextureDescriptor {
    label: Some("skin sheet"),
    size: extent,
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: wgpu::TextureFormat::Rgba8Unorm,
    usage: wgpu::TextureUsages::TEXTURE_BINDING
      | wgpu::TextureUsages::COPY_DST,
    view_formats: &[],
  });
  queue.write_texture(
    wgpu::TexelCopyTextureInfo {
      texture: &texture,
      mip_level: 0,
      origin: wgpu::Origin3d::ZERO,
      aspect: wgpu::TextureAspect::All,
    },
    bytes,
    wgpu::TexelCopyBufferLayout {
      offset: 0,
      bytes_per_row: Some(size.0 * 4),
      rows_per_image: Some(size.1),
    },
    extent,
  );
  let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("skins"),
    layout,
    entries: &[wgpu::BindGroupEntry {
      binding: 0,
      resource: wgpu::BindingResource::TextureView(&view),
    }],
  })
}

/// Where each picture of `sizes` (width, height) starts in a sheet at
/// least `least_width` texels wide, and the size of that sheet.
///
/// The pictures are laid in rows from the left, in the order given. A
/// picture that does not fit the row starts the next one, below the
/// tallest picture of the row. The sheet is as wide as `least_width` or
/// the widest picture, and at least one texel in each direction.
pub(crate) fn shelf_places(
  sizes: &[(u32, u32)],
  least_width: u32,
) -> SheetLayout {
  let widest = sizes.iter().map(|&(w, _)| w).max().unwrap_or(0);
  let width = least_width.max(widest).max(1);
  let mut origins = Vec::with_capacity(sizes.len());
  let (mut x, mut y, mut row) = (0_u32, 0_u32, 0_u32);
  for &(w, h) in sizes {
    if x + w > width {
      x = 0;
      y += row;
      row = 0;
    }
    origins.push((x, y));
    x += w;
    row = row.max(h);
  }
  (origins, (width, (y + row).max(1)))
}

/// Where each picture of `sizes` starts in the narrowest sheet that fits
/// a texture of `limit` texels a side, and the size of that sheet, or
/// None when no width fits.
///
/// The width starts at `least_width` and doubles, up to `limit`, while
/// the rows of `shelf_places` are too tall. So a pack with large
/// pictures gets a wider sheet instead of one that passes the limit
/// downward.
pub(crate) fn fit_places(
  sizes: &[(u32, u32)],
  least_width: u32,
  limit: u32,
) -> Option<SheetLayout> {
  let mut least = least_width.min(limit);
  loop {
    let (origins, (width, height)) = shelf_places(sizes, least);
    if width <= limit && height <= limit {
      return Some((origins, (width, height)));
    }
    if width > limit || least >= limit {
      return None;
    }
    least = least.saturating_mul(2).min(limit);
  }
}

/// Appends the six vertices of `face`, whose picture starts at `origin`
/// in the sheet, relative to `eye`. The face is built in one array and
/// appended once, since this runs for every face of every frame.
fn push_face(
  out: &mut Vec<u8>,
  face: &SkinFace,
  origin: (u32, u32),
  eye: Vec3,
) {
  let (tu, tv, tw, th) = face.rect;
  let (u0, v0) = (origin.0 + tu, origin.1 + tv);
  let (u1, v1) = (u0 + tw, v0 + th);
  // The texel coordinate of each corner: top left, top right, bottom
  // right, bottom left.
  let uvs = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
  let rect = [u0, v0, u1 - 1, v1 - 1];
  let overlay = match face.overlay {
    Some((rgb, alpha)) => [
      f32::from(rgb.r) / BYTE_MAX,
      f32::from(rgb.g) / BYTE_MAX,
      f32::from(rgb.b) / BYTE_MAX,
      alpha,
    ],
    None => [0.0; 4],
  };
  // A face without a tint is multiplied by white, which changes nothing.
  let tint = face.tint.map_or([1.0; 3], tint_of);
  // The words that every vertex of the face shares, after its position
  // and its texel coordinate: the rectangle, the light, the overlay, and
  // the tint.
  let shared: [[u8; 4]; 12] = [
    rect[0].to_le_bytes(),
    rect[1].to_le_bytes(),
    rect[2].to_le_bytes(),
    rect[3].to_le_bytes(),
    face.light.to_le_bytes(),
    overlay[0].to_le_bytes(),
    overlay[1].to_le_bytes(),
    overlay[2].to_le_bytes(),
    overlay[3].to_le_bytes(),
    tint[0].to_le_bytes(),
    tint[1].to_le_bytes(),
    tint[2].to_le_bytes(),
  ];
  let mut bytes = [0_u8; FACE_BYTES];
  let (vertices, _) = bytes.as_chunks_mut::<VERTEX_BYTES>();
  for (vertex, corner) in vertices.iter_mut().zip(CORNER_ORDER) {
    let rel = face.corners[corner] - eye;
    let (u, v) = uvs[corner];
    let own: [[u8; 4]; 5] = [
      (rel.x as f32).to_le_bytes(),
      (rel.y as f32).to_le_bytes(),
      (rel.z as f32).to_le_bytes(),
      (u as f32).to_le_bytes(),
      (v as f32).to_le_bytes(),
    ];
    let words = own.iter().chain(&shared);
    let (slots, _) = vertex.as_chunks_mut::<4>();
    for (slot, word) in slots.iter_mut().zip(words) {
      *slot = *word;
    }
  }
  out.extend_from_slice(&bytes);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Rgb;

  use super::*;

  /// The `f32` at byte `at` of `bytes`.
  fn float_at(bytes: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
  }

  /// The `u32` at byte `at` of `bytes`.
  fn word_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
  }

  /// A face in the plane z = 2, with a 4 by 2 texel rectangle at (8, 16).
  fn face() -> SkinFace {
    SkinFace {
      corners: [
        Vec3::new(0.0, 1.0, 2.0),
        Vec3::new(1.0, 1.0, 2.0),
        Vec3::new(1.0, 0.0, 2.0),
        Vec3::new(0.0, 0.0, 2.0),
      ],
      rect: (8, 16, 4, 2),
      key: SkinKey::Player,
      light: 0.75,
      overlay: Some((Rgb::from_hex(0xFF_00_00), 0.5)),
      tint: None,
    }
  }

  #[test]
  fn attributes_fill_the_skin_vertex() {
    let total: u64 = ATTRIBUTES.iter().map(|a| a.format.size()).sum();
    assert_eq!(total, SKIN_VERTEX_BYTES);
  }

  #[test]
  fn the_skin_shader_parses_and_is_valid() {
    let module = crate::gpu_pipeline::validated_wgsl("skin.wgsl", SHADER);
    let names: Vec<&str> =
      module.entry_points.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, vec!["vs_main", "fs_main"]);
  }

  #[test]
  fn the_shader_discards_below_the_solid_alpha_of_the_cpu_path() {
    // skin.rs draws a texel whose alpha byte is 0x80 or more.
    assert!(SHADER.contains("const SOLID_ALPHA: f32 = 128.0;"));
    assert!(crate::skin::Skin::is_solid(0x80_00_00_00));
    assert!(!crate::skin::Skin::is_solid(0x7F_00_00_00));
  }

  #[test]
  fn a_face_is_six_vertices() {
    let mut bytes = Vec::new();
    push_face(&mut bytes, &face(), (0, 0), Vec3::ZERO);
    assert_eq!(bytes.len(), FACE_VERTICES * SKIN_VERTEX_BYTES as usize);
  }

  #[test]
  fn positions_are_relative_to_the_eye() {
    let mut bytes = Vec::new();
    push_face(&mut bytes, &face(), (0, 0), Vec3::new(1.0, 1.0, 1.0));
    // The first vertex is the top left corner, (0, 1, 2).
    assert_eq!(float_at(&bytes, 0), -1.0);
    assert_eq!(float_at(&bytes, 4), 0.0);
    assert_eq!(float_at(&bytes, 8), 1.0);
  }

  #[test]
  fn texel_coordinates_start_at_the_place_of_the_picture() {
    let mut bytes = Vec::new();
    push_face(&mut bytes, &face(), (100, 200), Vec3::ZERO);
    let stride = SKIN_VERTEX_BYTES as usize;
    // Vertex 0 is the top left corner, 1 the top right, 2 the bottom
    // right, and 5 the bottom left. A swap of two of them would turn the
    // picture on its face.
    let uv = |vertex: usize| {
      let base = vertex * stride;
      (float_at(&bytes, base + 12), float_at(&bytes, base + 16))
    };
    assert_eq!(uv(0), (108.0, 216.0));
    assert_eq!(uv(1), (112.0, 216.0));
    assert_eq!(uv(2), (112.0, 218.0));
    assert_eq!(uv(5), (108.0, 218.0));
    // Each texel coordinate lies at its own corner of the face.
    let x = |vertex: usize| float_at(&bytes, vertex * stride);
    let y = |vertex: usize| float_at(&bytes, vertex * stride + 4);
    assert_eq!((x(0), y(0)), (0.0, 1.0));
    assert_eq!((x(1), y(1)), (1.0, 1.0));
    assert_eq!((x(2), y(2)), (1.0, 0.0));
    assert_eq!((x(5), y(5)), (0.0, 0.0));
    // The rectangle holds the first and the last texel of the face.
    let rect: Vec<u32> =
      (0..4).map(|k| word_at(&bytes, 20 + 4 * k)).collect();
    assert_eq!(rect, vec![108, 216, 111, 217]);
  }

  #[test]
  fn the_light_and_the_overlay_ride_on_every_vertex() {
    let mut bytes = Vec::new();
    push_face(&mut bytes, &face(), (0, 0), Vec3::ZERO);
    let stride = SKIN_VERTEX_BYTES as usize;
    for vertex in 0..FACE_VERTICES {
      let base = vertex * stride;
      assert_eq!(float_at(&bytes, base + 36), 0.75);
      assert_eq!(float_at(&bytes, base + 40), 1.0);
      assert_eq!(float_at(&bytes, base + 44), 0.0);
      assert_eq!(float_at(&bytes, base + 52), 0.5);
    }
  }

  #[test]
  fn a_face_without_overlay_blends_nothing() {
    let plain = SkinFace {
      overlay: None,
      ..face()
    };
    let mut bytes = Vec::new();
    push_face(&mut bytes, &plain, (0, 0), Vec3::ZERO);
    assert_eq!(float_at(&bytes, 52), 0.0);
  }

  #[test]
  fn r565_the_tint_rides_on_every_vertex_and_none_is_white() {
    let dyed = SkinFace {
      tint: Some(Rgb::from_hex(0xFF_00_33)),
      ..face()
    };
    let stride = SKIN_VERTEX_BYTES as usize;
    for (face, want) in [(dyed, [1.0, 0.0, 0.2]), (face(), [1.0; 3])] {
      let mut bytes = Vec::new();
      push_face(&mut bytes, &face, (0, 0), Vec3::ZERO);
      for vertex in 0..FACE_VERTICES {
        let base = vertex * stride + 56;
        let tint = [0, 4, 8].map(|at| float_at(&bytes, base + at));
        assert_eq!(tint, want, "vertex {vertex}");
      }
    }
  }

  #[test]
  fn pictures_are_laid_in_rows() {
    let sizes = [(64, 64), (128, 128), (64, 32), (128, 64)];
    let (origins, size) = shelf_places(&sizes, 256);
    assert_eq!(origins, vec![(0, 0), (64, 0), (192, 0), (0, 128)]);
    assert_eq!(size, (256, 192));
  }

  #[test]
  fn a_wide_picture_widens_the_sheet() {
    let (origins, size) = shelf_places(&[(2048, 16), (8, 8)], 1024);
    assert_eq!(origins, vec![(0, 0), (0, 16)]);
    assert_eq!(size, (2048, 24));
  }

  #[test]
  fn no_pictures_give_a_one_texel_sheet() {
    let (origins, size) = shelf_places(&[], 0);
    assert!(origins.is_empty());
    assert_eq!(size, (1, 1));
  }

  #[test]
  fn a_sheet_that_is_too_tall_is_widened_to_fit() {
    // Seventeen pictures of 1024 by 1024 after 33 small ones, as a pack
    // of 16 times the base size gives: 1024 wide, the rows would be
    // 17,600 texels tall, past a limit of 8192.
    let mut sizes = vec![(64, 64); 33];
    sizes.extend([(1024, 1024); 17]);
    let (_, tall) = shelf_places(&sizes, 1024);
    assert!(tall.1 > 8192, "the fixed sheet fits: {tall:?}");
    let (origins, (width, height)) =
      fit_places(&sizes, 1024, 8192).expect("a wider sheet fits");
    assert!(width <= 8192 && height <= 8192, "{width} by {height}");
    assert!(width > 1024, "the sheet did not widen");
    assert_eq!(origins.len(), sizes.len());
  }

  #[test]
  fn a_sheet_that_fits_keeps_its_least_width() {
    let sizes = [(64, 64), (128, 128), (64, 32)];
    let fitted = fit_places(&sizes, 1024, 8192);
    assert_eq!(fitted, Some(shelf_places(&sizes, 1024)));
  }

  #[test]
  fn pictures_that_fit_no_sheet_are_refused() {
    // Seventeen pictures of 2048 by 2048 hold more texels than a sheet
    // of 8192 by 8192.
    assert_eq!(fit_places(&[(2048, 2048); 17], 1024, 8192), None);
    // One picture wider than the limit fits no sheet either.
    assert_eq!(fit_places(&[(9000, 16)], 1024, 8192), None);
  }

  #[test]
  fn the_face_bytes_are_the_vertices_in_order() {
    // Each vertex holds its position, its texel coordinate, then the
    // words that the face shares.
    let mut bytes = Vec::new();
    push_face(&mut bytes, &face(), (0, 0), Vec3::ZERO);
    let stride = SKIN_VERTEX_BYTES as usize;
    // Vertices 0 and 3 are both the top left corner, 2 and 4 both the
    // bottom right.
    assert_eq!(bytes[0..stride], bytes[3 * stride..4 * stride]);
    assert_eq!(bytes[2 * stride..3 * stride], bytes[4 * stride..5 * stride]);
    // Vertex 5 is the bottom left corner, (0, 0, 2), at texel (8, 18).
    let last = 5 * stride;
    assert_eq!(float_at(&bytes, last), 0.0);
    assert_eq!(float_at(&bytes, last + 4), 0.0);
    assert_eq!(float_at(&bytes, last + 8), 2.0);
    assert_eq!(float_at(&bytes, last + 12), 8.0);
    assert_eq!(float_at(&bytes, last + 16), 18.0);
  }

  #[test]
  fn no_two_pictures_overlap() {
    let sizes: Vec<(u32, u32)> =
      (1..40).map(|k| (16 + 8 * (k % 7), 16 + 4 * (k % 5))).collect();
    let (origins, (width, height)) = shelf_places(&sizes, 256);
    for (a, (&(ax, ay), &(aw, ah))) in
      origins.iter().zip(&sizes).enumerate()
    {
      assert!(ax + aw <= width && ay + ah <= height);
      for (&(bx, by), &(bw, bh)) in
        origins.iter().zip(&sizes).skip(a + 1)
      {
        let apart =
          ax + aw <= bx || bx + bw <= ax || ay + ah <= by || by + bh <= ay;
        assert!(apart, "pictures overlap at {ax},{ay} and {bx},{by}");
      }
    }
  }
}
