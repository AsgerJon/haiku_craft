//! GpuSkins: the skin sheet and the pipeline that draws skin faces.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::entity_model::EntityModel;
use crate::flat_batch::FlatBatch;
use crate::gpu_frame::from_eye;
use crate::gpu_grow_buffer::GpuGrowBuffer;
use crate::gpu_layouts::GpuLayouts;
use crate::gpu_pipeline::{create_pipeline, PipelineDesc, QUAD_VERTICES};
use crate::skin_face::SkinFace;
use crate::skin_key::SkinKey;
use crate::skin_place::SkinPlace;
use crate::sky_constants::{sky_shader, SkyText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the skin shader itself (`shader_source`).
const SHADER: &str = include_str!("shaders/skin.wgsl");

/// The bytes of one skin face, one instance for its six vertices: the four
/// corners, the texel rectangle, the light, the overlay, and the tint
/// (R565, R648).
pub(crate) const SKIN_FACE_BYTES: u64 = 88;

/// The attributes of a skin face, in the order of `FaceIn` in the shader.
///
/// The light and the overlay stay as they are, since a share of an overlay
/// can bring a texel to the middle between two bytes, where the last bit
/// tells. The tint goes in bytes: the shader rounds a texel times the tint
/// to a byte, and no product of two bytes comes near such a middle (R648).
const ATTRIBUTES: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
  0 => Float32x3,
  1 => Float32x3,
  2 => Float32x3,
  3 => Float32x3,
  4 => Uint32x4,
  5 => Float32,
  6 => Float32x4,
  7 => Unorm8x4,
];

/// The bind group index of the skin sheet.
pub(crate) const SKIN_GROUP: u32 = 2;

/// How far up in the third word of a face's rectangle the texels to a 16th
/// of a block lie for a face that shimmers (R590). A sheet has at most
/// `Limits::max_texture_dimension_2d` texels a side, 8192 by default, so
/// the texels of a rectangle leave the upper half of a word free.
const GLINT_SHIFT: u32 = 16;

/// The least width of the skin sheet in texels (own tunable). The sheet
/// widens when a picture is wider, or when the pictures do not fit the
/// device's largest texture at this width (see `fit_places`).
const SHEET_WIDTH: u32 = 1024;

/// The bytes of one skin face, as a length.
const FACE_BYTES: usize = SKIN_FACE_BYTES as usize;

/// The bytes of a face that hold its four corners.
const PLACE_BYTES: usize = 48;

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
/// a batch. The sheet is rebuilt when the models' pictures change. A new
/// design of a banner or a shield changes only its slot of the page
/// `SkinKey::Arms`, which is written into the sheet that is there (R652).
#[derive(Debug)]
pub(crate) struct GpuSkins {
  /// The pipeline: depth test and write, no blend, holes discarded.
  pipeline: wgpu::RenderPipeline,
  /// The layout of group 2, the sheet.
  layout: wgpu::BindGroupLayout,
  /// The sheet.
  texture: wgpu::Texture,
  /// Group 2: the sheet.
  group: wgpu::BindGroup,
  /// Where each picture lies in the sheet.
  places: Vec<SkinPlace>,
  /// The revision of the models' pictures the sheet holds, or None before
  /// the first build.
  revision: Option<u64>,
  /// The faces of the frame, one instance each (R648): the faces of the
  /// world batch, then the faces of the hand batch.
  faces: GpuGrowBuffer,
  /// The number of faces that `faces` holds for the world batch.
  world_faces: u32,
  /// The number of faces that `faces` holds for the hand batch, which
  /// follow those of the world batch.
  hand_faces: u32,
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
      source: wgpu::ShaderSource::Wgsl(shader_source().into()),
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
          Some(&layouts.glint),
        ],
        immediate_size: 0,
      });
    let vertex = wgpu::VertexBufferLayout {
      array_stride: SKIN_FACE_BYTES,
      step_mode: wgpu::VertexStepMode::Instance,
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
    let (texture, group) =
      upload_sheet(device, queue, &layout, (1, 1), &[0; 4]);
    let faces = GpuGrowBuffer::new(
      device,
      "skin face instances",
      wgpu::BufferUsages::VERTEX,
    );
    GpuSkins {
      pipeline,
      layout,
      texture,
      group,
      places: Vec::new(),
      revision: None,
      faces,
      world_faces: 0,
      hand_faces: 0,
    }
  }

  /// Rebuilds the sheet from the pictures of `models`, when they changed
  /// since the last build. Else it writes the designs that were composed
  /// since the last call into their slots (R652).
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
    let fresh = models.take_fresh_arms();
    if self.revision == Some(revision) {
      self.write_arms(queue, models, &fresh);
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
    (self.texture, self.group) =
      upload_sheet(device, queue, &self.layout, (width, height), &bytes);
    self.places = keys
      .into_iter()
      .zip(origins)
      .zip(sizes)
      .map(|((key, origin), size)| SkinPlace { key, origin, size })
      .collect();
    self.revision = Some(revision);
  }

  /// Writes the slots `slots` of the page of the arms of `models` into the
  /// sheet, which has the page already (R652). In a frame without a new
  /// design there are none.
  fn write_arms(
    &self,
    queue: &wgpu::Queue,
    models: &EntityModel,
    slots: &[usize],
  ) {
    if slots.is_empty() {
      return;
    }
    let page = place_of(&self.places, SkinKey::Arms).origin;
    for &slot in slots {
      let (at, size, bytes) = models.with_arms(|arms| arms.slot_bytes(slot));
      let origin = wgpu::Origin3d {
        x: page.0 + at.0,
        y: page.1 + at.1,
        z: 0,
      };
      write_part(queue, &self.texture, origin, size, &bytes);
    }
  }

  /// Writes the skin faces of the `world` batch and then of the `hand`
  /// batch, relative to `eye`, as the instances of the frame. Returns the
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
    let count = |batch: &FlatBatch| {
      u32::try_from(batch.faces().len())
        .expect("the skin face count fits in a u32")
    };
    self.world_faces = count(world);
    self.hand_faces = count(hand);
    let places = &self.places;
    self.faces.fill(device, queue, |out| {
      push_instances(out, world.faces(), places, eye);
      push_instances(out, hand.faces(), places, eye);
    })
  }

  /// Draws the faces of the world batch written for the frame. The frame
  /// group, the draw slot and the shimmer of worn armour must be bound.
  /// Returns the draw calls issued, zero or one.
  pub(crate) fn draw_world(&self, pass: &mut wgpu::RenderPass<'_>) -> u32 {
    self.draw_range(pass, 0, self.world_faces)
  }

  /// Draws the faces of the hand batch written for the frame, as
  /// `draw_world` draws those of the world batch.
  pub(crate) fn draw_hand(&self, pass: &mut wgpu::RenderPass<'_>) -> u32 {
    self.draw_range(pass, self.world_faces, self.hand_faces)
  }

  /// Draws `count` faces from face `first`. Returns the draw calls issued,
  /// zero or one.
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
    pass.set_vertex_buffer(0, self.faces.buffer().slice(..));
    pass.draw(0..QUAD_VERTICES, first..first + count);
    1
  }
}

/// The shader source: the figures of the look, the twilight, and then the
/// skin shader itself (R710).
fn shader_source() -> String {
  sky_shader(&[SkyText::Twilight], SHADER)
}

/// The place in `places`, those of the sheet, of the picture of `key`.
///
/// # Panics
///
/// When the sheet does not hold the picture.
fn place_of(places: &[SkinPlace], key: SkinKey) -> SkinPlace {
  places
    .iter()
    .find(|place| place.key == key)
    .copied()
    .unwrap_or_else(|| panic!("the skin sheet holds no picture {key:?}"))
}

/// Writes `bytes`, `size` texels of R, G, B and A row by row, into `texture`
/// from the texel `origin` on.
fn write_part(
  queue: &wgpu::Queue,
  texture: &wgpu::Texture,
  origin: wgpu::Origin3d,
  size: (u32, u32),
  bytes: &[u8],
) {
  queue.write_texture(
    wgpu::TexelCopyTextureInfo {
      texture,
      mip_level: 0,
      origin,
      aspect: wgpu::TextureAspect::All,
    },
    bytes,
    wgpu::TexelCopyBufferLayout {
      offset: 0,
      bytes_per_row: Some(size.0 * 4),
      rows_per_image: Some(size.1),
    },
    wgpu::Extent3d {
      width: size.0,
      height: size.1,
      depth_or_array_layers: 1,
    },
  );
}

/// A sheet texture of `size` texels holding `bytes` (R, G, B, A per
/// texel), and the same bound as group 2 of `layout`.
fn upload_sheet(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  layout: &wgpu::BindGroupLayout,
  size: (u32, u32),
  bytes: &[u8],
) -> (wgpu::Texture, wgpu::BindGroup) {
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
  write_part(queue, &texture, wgpu::Origin3d::ZERO, size, bytes);
  let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
  let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("skins"),
    layout,
    entries: &[wgpu::BindGroupEntry {
      binding: 0,
      resource: wgpu::BindingResource::TextureView(&view),
    }],
  });
  (texture, group)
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

/// Appends the instance of each face of `faces` to `out`, relative to `eye`
/// and with the texels where `places` has its picture.
///
/// This runs for every face of every frame. The faces come in runs of one
/// picture, so what a run shares is done once for it: the place is looked
/// up, and the furthest texels of the run are held against the picture
/// (R648).
///
/// # Panics
///
/// When `places` does not have the picture of a face, or a face reads
/// texels outside its picture.
fn push_instances(
  out: &mut Vec<u8>,
  faces: &[SkinFace],
  places: &[SkinPlace],
  eye: Vec3,
) {
  out.reserve(faces.len() * FACE_BYTES);
  for run in faces.chunk_by(|one, next| one.key == next.key) {
    let place = place_of(places, run[0].key);
    let mut ends = (0_u32, 0_u32);
    for face in run {
      let (tu, tv, tw, th) = face.rect;
      ends = (ends.0.max(tu + tw), ends.1.max(tv + th));
      out.extend_from_slice(&face_bytes(face, place.origin, eye));
    }
    assert!(
      place.holds((0, 0, ends.0, ends.1)),
      "the texels of a face end at {ends:?}, outside the {} by {} picture \
       {:?}",
      place.size.0,
      place.size.1,
      place.key
    );
  }
}

/// The instance of `face`, whose picture starts at `origin` in the sheet,
/// relative to `eye`: the corners top left, top right, bottom right, and
/// bottom left, and then what the whole face shares.
///
/// The four corners are sent, though the last one follows from the others:
/// worked out in single precision it would not be the same to the last bit.
/// The texel coordinates of the corners do follow from the rectangle, whose
/// numbers are whole (`vs_main` in `skin.wgsl`, R648).
fn face_bytes(
  face: &SkinFace,
  origin: (u32, u32),
  eye: Vec3,
) -> [u8; FACE_BYTES] {
  let corners = face
    .corners
    .map(|corner| from_eye(corner, eye).map(f32::to_le_bytes));
  let (tu, tv, tw, th) = face.rect;
  let (u, v) = (origin.0 + tu, origin.1 + tv);
  // The shimmer adds no word to a face, so a face without it costs what it
  // did (R590).
  let glint = face.glint.unwrap_or(0) << GLINT_SHIFT;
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
  // The fourth byte is not read.
  let tint = match face.tint {
    Some(rgb) => [rgb.r, rgb.g, rgb.b, u8::MAX],
    None => [u8::MAX; 4],
  };
  let look = [
    u,
    v,
    (u + tw - 1) | glint,
    v + th - 1,
    face.light.to_bits(),
    overlay[0].to_bits(),
    overlay[1].to_bits(),
    overlay[2].to_bits(),
    overlay[3].to_bits(),
    u32::from_le_bytes(tint),
  ];
  let mut bytes = [0_u8; FACE_BYTES];
  let (places, looks) = bytes.split_at_mut(PLACE_BYTES);
  places.copy_from_slice(corners.as_flattened().as_flattened());
  looks.copy_from_slice(look.map(u32::to_le_bytes).as_flattened());
  bytes
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::MobKind;
  use haiku_core::Rgb;

  use super::*;
  use crate::gpu_pipeline::{corner_order_wgsl, CORNER_ORDER};
  use crate::potion_look::tint_of;

  /// Where the rectangle of a face starts in its bytes.
  const RECT_AT: usize = PLACE_BYTES;

  /// Where the light of a face starts in its bytes.
  const LIGHT_AT: usize = RECT_AT + 16;

  /// Where the overlay of a face starts in its bytes.
  const OVERLAY_AT: usize = LIGHT_AT + 4;

  /// Where the tint of a face starts in its bytes.
  const TINT_AT: usize = OVERLAY_AT + 16;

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
      glint: None,
    }
  }

  /// The same face with the tint `rgb` (0xRRGGBB).
  fn dyed(rgb: u32) -> SkinFace {
    SkinFace {
      tint: Some(Rgb::from_hex(rgb)),
      ..face()
    }
  }

  /// The place and the texel coordinate of vertex `vertex` of the face
  /// `bytes`, as `vs_main` of `skin.wgsl` unpacks them.
  fn unpacked(bytes: &[u8], vertex: usize) -> ([f32; 3], [f32; 2]) {
    let corner = CORNER_ORDER[vertex] as usize;
    let place = [0, 4, 8].map(|at| float_at(bytes, 12 * corner + at));
    let [u, v, last_u, last_v] =
      [0, 4, 8, 12].map(|at| word_at(bytes, RECT_AT + at) & 0xFFFF);
    let start = [u as f32, v as f32];
    let end = [(last_u + 1) as f32, (last_v + 1) as f32];
    let uvs = [start, [end[0], start[1]], end, [start[0], end[1]]];
    (place, uvs[corner])
  }

  #[test]
  fn attributes_fill_the_skin_face() {
    let total: u64 = ATTRIBUTES.iter().map(|a| a.format.size()).sum();
    assert_eq!(total, SKIN_FACE_BYTES);
    assert_eq!(ATTRIBUTES[4].offset, RECT_AT as u64);
    assert_eq!(ATTRIBUTES[5].offset, LIGHT_AT as u64);
    assert_eq!(ATTRIBUTES[6].offset, OVERLAY_AT as u64);
    assert_eq!(ATTRIBUTES[7].offset, TINT_AT as u64);
    // Within what every device gives that the game asks for.
    let limits = wgpu::Limits::default();
    assert!(ATTRIBUTES.len() <= limits.max_vertex_attributes as usize);
  }

  #[test]
  fn the_skin_shader_parses_and_is_valid() {
    let source = shader_source();
    let module = crate::gpu_pipeline::validated_wgsl("skin.wgsl", &source);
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
  fn r648_a_face_is_one_instance_of_88_bytes() {
    let mut out = Vec::new();
    let place = SkinPlace {
      key: SkinKey::Player,
      origin: (100, 200),
      size: (64, 64),
    };
    let (one, other) = (face(), dyed(0x00_FF_00));
    push_instances(&mut out, &[one, other], &[place], Vec3::ZERO);
    assert_eq!(out.len(), 2 * 88, "it was 408 for each face");
    let (first, second) = out.split_at(FACE_BYTES);
    assert_eq!(first, face_bytes(&one, (100, 200), Vec3::ZERO));
    assert_eq!(second, face_bytes(&other, (100, 200), Vec3::ZERO));
    // The faces of the hand follow those of the world.
    push_instances(&mut out, &[other], &[place], Vec3::ZERO);
    assert_eq!(out[2 * FACE_BYTES..], out[FACE_BYTES..2 * FACE_BYTES]);
  }

  #[test]
  fn r648_each_run_of_faces_starts_at_the_place_of_its_picture() {
    let place = |key: SkinKey, origin: (u32, u32)| SkinPlace {
      key,
      origin,
      size: (64, 64),
    };
    let zombie = SkinKey::Mob(MobKind::Zombie);
    let places =
      [place(SkinKey::Player, (0, 0)), place(zombie, (64, 128))];
    let other = SkinFace {
      key: zombie,
      ..face()
    };
    let mut out = Vec::new();
    push_instances(&mut out, &[face(), other, face()], &places, Vec3::ZERO);
    let (faces, _) = out.as_chunks::<FACE_BYTES>();
    let starts: Vec<(u32, u32)> = faces
      .iter()
      .map(|bytes| (word_at(bytes, RECT_AT), word_at(bytes, RECT_AT + 4)))
      .collect();
    assert_eq!(starts, vec![(8, 16), (72, 144), (8, 16)]);
  }

  #[test]
  #[should_panic(expected = "outside the 64 by 17 picture Player")]
  fn r648_a_face_that_leaves_its_picture_is_refused() {
    // The face ends at row 18, and another one of its run does not.
    let short = SkinPlace {
      key: SkinKey::Player,
      origin: (0, 0),
      size: (64, 17),
    };
    let inside = SkinFace {
      rect: (0, 0, 4, 2),
      ..face()
    };
    let faces = [face(), inside];
    push_instances(&mut Vec::new(), &faces, &[short], Vec3::ZERO);
  }

  #[test]
  #[should_panic(expected = "holds no picture Player")]
  fn r648_a_face_without_a_picture_in_the_sheet_is_refused() {
    push_instances(&mut Vec::new(), &[face()], &[], Vec3::ZERO);
  }

  #[test]
  fn positions_are_relative_to_the_eye() {
    let bytes = face_bytes(&face(), (0, 0), Vec3::new(1.0, 1.0, 1.0));
    // The first corner is the top left one, (0, 1, 2).
    assert_eq!(float_at(&bytes, 0), -1.0);
    assert_eq!(float_at(&bytes, 4), 0.0);
    assert_eq!(float_at(&bytes, 8), 1.0);
  }

  #[test]
  fn r648_an_instance_unpacks_to_the_six_vertices_that_were_written() {
    // The last corner does not lie in the plane of the others, so that it
    // is seen to be the one that was given.
    let mut bent = face();
    bent.corners[3] = Vec3::new(0.1, 0.2, 2.3);
    let eye = Vec3::new(0.3, -64.7, 1_000.1);
    let bytes = face_bytes(&bent, (100, 200), eye);
    // The corners and the texel coordinates as each vertex had them before
    // R648: top left, top right, bottom right, bottom left.
    let uvs = [
      [108.0, 216.0],
      [112.0, 216.0],
      [112.0, 218.0],
      [108.0, 218.0],
    ];
    for (vertex, corner) in [0, 1, 2, 0, 2, 3].into_iter().enumerate() {
      let (place, uv) = unpacked(&bytes, vertex);
      let rel = bent.corners[corner] - eye;
      let wanted = [rel.x as f32, rel.y as f32, rel.z as f32];
      assert_eq!(place, wanted, "vertex {vertex}");
      assert_eq!(uv, uvs[corner], "vertex {vertex}");
    }
  }

  #[test]
  fn r648_the_skin_shader_unpacks_a_face_in_the_corner_order() {
    for line in [
      corner_order_wgsl(),
      "f.top_left, f.top_right, f.bottom_right, f.bottom_left".to_string(),
      "let start = vec2<f32>(f.rect.xy);".to_string(),
      "(f.rect.zw & vec2<u32>(0xffffu)) + vec2<u32>(1u)".to_string(),
      "start, vec2<f32>(end.x, start.y), end, vec2<f32>(start.x, end.y)"
        .to_string(),
      "let corner = order[index];".to_string(),
      "let rel = places[corner] + draw.origin.xyz;".to_string(),
      "out.uv = uvs[corner];".to_string(),
      "out.rect = f.rect;".to_string(),
      "@location(2) @interpolate(flat) rect: vec4<u32>,".to_string(),
    ] {
      assert!(SHADER.contains(&line), "the shader holds: {line}");
    }
  }

  #[test]
  fn texel_coordinates_start_at_the_place_of_the_picture() {
    let bytes = face_bytes(&face(), (100, 200), Vec3::ZERO);
    // Vertex 0 is the top left corner, 1 the top right, 2 the bottom
    // right, and 5 the bottom left. A swap of two of them would turn the
    // picture on its face.
    let uv = |vertex: usize| unpacked(&bytes, vertex).1;
    assert_eq!(uv(0), [108.0, 216.0]);
    assert_eq!(uv(1), [112.0, 216.0]);
    assert_eq!(uv(2), [112.0, 218.0]);
    assert_eq!(uv(5), [108.0, 218.0]);
    // Each texel coordinate lies at its own corner of the face.
    let place = |vertex: usize| unpacked(&bytes, vertex).0;
    assert_eq!(place(0), [0.0, 1.0, 2.0]);
    assert_eq!(place(1), [1.0, 1.0, 2.0]);
    assert_eq!(place(2), [1.0, 0.0, 2.0]);
    assert_eq!(place(5), [0.0, 0.0, 2.0]);
    // The rectangle holds the first and the last texel of the face.
    let rect: Vec<u32> =
      (0..4).map(|k| word_at(&bytes, RECT_AT + 4 * k)).collect();
    assert_eq!(rect, vec![108, 216, 111, 217]);
  }

  #[test]
  fn the_light_and_the_overlay_ride_on_the_face() {
    let bytes = face_bytes(&face(), (0, 0), Vec3::ZERO);
    assert_eq!(float_at(&bytes, LIGHT_AT), 0.75);
    let overlay =
      [0, 4, 8, 12].map(|at| float_at(&bytes, OVERLAY_AT + at));
    assert_eq!(overlay, [1.0, 0.0, 0.0, 0.5]);
  }

  #[test]
  fn a_face_without_overlay_blends_nothing() {
    let plain = SkinFace {
      overlay: None,
      ..face()
    };
    let bytes = face_bytes(&plain, (0, 0), Vec3::ZERO);
    assert_eq!(float_at(&bytes, OVERLAY_AT + 12), 0.0);
  }

  #[test]
  fn r565_the_tint_rides_on_the_face_and_none_is_white() {
    for (face, want) in [
      (dyed(0xFF_00_33), [0xFF_u8, 0x00, 0x33]),
      (face(), [0xFF, 0xFF, 0xFF]),
    ] {
      let bytes = face_bytes(&face, (0, 0), Vec3::ZERO);
      assert_eq!(bytes[TINT_AT..TINT_AT + 3], want);
    }
  }

  #[test]
  fn r648_a_tint_in_bytes_gives_every_texel_the_byte_it_had() {
    // The shader rounds the texel times the tint to a byte. A step or two
    // of a float in the tint, more than a device may lose when it reads the
    // byte, never changes that byte.
    let shown = |texel: f32, tint: f32| {
      (texel * tint * BYTE_MAX + 0.5).floor() as u32
    };
    for tint in 0..=255_u8 {
      let [exact, _, _] = tint_of(Rgb {
        r: tint,
        g: 0,
        b: 0,
      });
      let below = exact.next_down().next_down().max(0.0);
      let above = exact.next_up().next_up();
      for texel in 0..=255_u8 {
        let share = f32::from(texel) / BYTE_MAX;
        let byte = shown(share, exact);
        // The whole number nearest to the product, as tint_texel has it.
        let product = u32::from(texel) * u32::from(tint);
        assert_eq!(byte, (product + 127) / 255, "{texel} by {tint}");
        assert_eq!(byte, shown(share, below), "{texel} by {tint}");
        assert_eq!(byte, shown(share, above), "{texel} by {tint}");
      }
    }
  }

  #[test]
  fn r590_the_shimmer_rides_in_the_free_bits_of_the_rectangle() {
    let enchanted = SkinFace {
      glint: Some(2),
      ..face()
    };
    let plain = face_bytes(&face(), (100, 200), Vec3::ZERO);
    let lit = face_bytes(&enchanted, (100, 200), Vec3::ZERO);
    let at = RECT_AT + 8;
    assert_eq!(word_at(&plain, at), 111);
    assert_eq!(word_at(&lit, at), 111 | (2 << 16));
    // The rest of the face is the same, and so are its vertices.
    assert_eq!(plain[..at], lit[..at]);
    assert_eq!(plain[at + 4..], lit[at + 4..]);
    for vertex in 0..CORNER_ORDER.len() {
      assert_eq!(unpacked(&plain, vertex), unpacked(&lit, vertex));
    }
  }

  #[test]
  fn r590_the_skin_shader_adds_the_shimmer_as_the_cpu_path_does() {
    use crate::glint_art::GLINT_SIDE;
    use crate::world_glint::UNIT_GLINT;
    for line in [
      format!("const GLINT_SIDE: u32 = {GLINT_SIDE}u;"),
      format!("const UNIT_GLINT: f32 = {UNIT_GLINT:.1};"),
      format!("let fine = in.rect.z >> {GLINT_SHIFT}u;"),
      "let high = vec2<i32>(in.rect.zw & vec2<u32>(0xffffu));".to_string(),
      "(vec2<f32>(spot - low) + 0.5) / f32(fine) * UNIT_GLINT;".to_string(),
      "floor(middle + frame.fog_flags.zw)".to_string(),
      "vec2<i32>(place % vec2<u32>(GLINT_SIDE))".to_string(),
      "lit = min(lit + light.rgb, vec3<f32>(1.0));".to_string(),
    ] {
      assert!(SHADER.contains(&line), "the shader holds: {line}");
    }
    // The fog takes the light with the colour.
    let add = SHADER.find("lit + light.rgb").expect("the light");
    let fog = SHADER.rfind("fog_mix(lit").expect("the fog");
    assert!(add < fog, "the light is added before the fog");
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
