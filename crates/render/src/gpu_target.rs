//! GpuTarget: the colour and depth textures the world is drawn into. The
//! composite pass reads the colour as the world layer of the frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The colour format of the world target: eight bits a channel with no
/// gamma step, so the composite pass reads the very bytes the world
/// passes wrote.
pub(crate) const COLOUR_FORMAT: wgpu::TextureFormat =
  wgpu::TextureFormat::Rgba8Unorm;

/// The depth format of the world target, cleared to 0 for reversed-Z.
pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat =
  wgpu::TextureFormat::Depth32Float;

/// The clear colour of the world target, black as on the CPU path.
const CLEAR_COLOUR: wgpu::Color = wgpu::Color {
  r: 0.0,
  g: 0.0,
  b: 0.0,
  a: 1.0,
};

/// The depth a cleared pixel holds: the far end of reversed-Z.
pub(crate) const CLEAR_DEPTH: f32 = 0.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The offscreen colour and depth textures at one frame size
/// (architecture section 8).
///
/// The world and the hand are drawn into them. The colour is then bound
/// as a texture by the composite pass, which lays the HUD and the screens
/// over it into a target of its own (`GpuShot`, lag stage 27). The colour
/// is copied for the CPU from here in one frame only: that of which the
/// picture of a saved world is made (`GpuPicture`, R606).
///
/// The clouds read the depth of the land and write their own into it, and
/// no pass may do both with one texture. So they read a copy (R587).
#[derive(Debug)]
pub(crate) struct GpuTarget {
  /// Width in pixels, the frame width.
  width: u32,
  /// Height in pixels, the frame height.
  height: u32,
  /// The colour texture the passes render into and the composite reads.
  colour: wgpu::Texture,
  /// The depth texture the passes test and write.
  depth: wgpu::Texture,
  /// The depth of the land, copied from `depth` for the clouds (R587).
  land: wgpu::Texture,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuTarget {
  /// Textures for a `width` by `height` frame.
  ///
  /// # Panics
  ///
  /// When `width` or `height` is 0.
  pub(crate) fn new(
    device: &wgpu::Device,
    width: u32,
    height: u32,
  ) -> GpuTarget {
    assert!(width > 0 && height > 0, "a target needs a non-zero size");
    let size = wgpu::Extent3d {
      width,
      height,
      depth_or_array_layers: 1,
    };
    let colour = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("world colour"),
      size,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: COLOUR_FORMAT,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_SRC,
      view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("world depth"),
      size,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: DEPTH_FORMAT,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::COPY_SRC,
      view_formats: &[],
    });
    let land = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("land depth"),
      size,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: DEPTH_FORMAT,
      usage: wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
    });
    GpuTarget {
      width,
      height,
      colour,
      depth,
      land,
    }
  }

  /// The frame width in pixels.
  pub(crate) fn width(&self) -> u32 {
    self.width
  }

  /// The frame height in pixels.
  pub(crate) fn height(&self) -> u32 {
    self.height
  }

  /// A view of the colour texture, for a render pass attachment or for
  /// the composite pass to read.
  pub(crate) fn colour_view(&self) -> wgpu::TextureView {
    self
      .colour
      .create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// A view of the depth texture, for a render pass attachment.
  pub(crate) fn depth_view(&self) -> wgpu::TextureView {
    self
      .depth
      .create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// Begins the first pass of a picture, over a cleared colour and depth
  /// (R592).
  pub(crate) fn begin<'encoder>(
    &self,
    encoder: &'encoder mut wgpu::CommandEncoder,
  ) -> wgpu::RenderPass<'encoder> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("world"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &self.colour_view(),
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(CLEAR_COLOUR),
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: Some(
        wgpu::RenderPassDepthStencilAttachment {
          view: &self.depth_view(),
          depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Clear(CLEAR_DEPTH),
            store: wgpu::StoreOp::Store,
          }),
          stencil_ops: None,
        },
      ),
      occlusion_query_set: None,
      timestamp_writes: None,
      multiview_mask: None,
    })
  }

  /// Records the copy of the colour as it is now, between two passes, into
  /// `buffer`, with `row_bytes` bytes from row to row (R606).
  pub(crate) fn copy_colour(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    buffer: &wgpu::Buffer,
    row_bytes: u32,
  ) {
    encoder.copy_texture_to_buffer(
      self.colour.as_image_copy(),
      wgpu::TexelCopyBufferInfo {
        buffer,
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(row_bytes),
          rows_per_image: Some(self.height),
        },
      },
      self.colour.size(),
    );
  }

  /// Records the copy of the depth as it is now, between two passes, and
  /// returns a view of the copy, for the clouds to read (R587).
  pub(crate) fn copy_depth(
    &self,
    encoder: &mut wgpu::CommandEncoder,
  ) -> wgpu::TextureView {
    encoder.copy_texture_to_texture(
      self.depth.as_image_copy(),
      self.land.as_image_copy(),
      self.depth.size(),
    );
    self
      .land
      .create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// Begins a pass that draws on over the colour and the depth that the
  /// passes before it left (R587).
  pub(crate) fn resume<'encoder>(
    &self,
    encoder: &'encoder mut wgpu::CommandEncoder,
  ) -> wgpu::RenderPass<'encoder> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("world over the clouds"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &self.colour_view(),
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Load,
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: Some(
        wgpu::RenderPassDepthStencilAttachment {
          view: &self.depth_view(),
          depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Load,
            store: wgpu::StoreOp::Store,
          }),
          stencil_ops: None,
        },
      ),
      occlusion_query_set: None,
      timestamp_writes: None,
      multiview_mask: None,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
