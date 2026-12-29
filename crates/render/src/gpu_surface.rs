//! GpuSurface: the surface of the window, which the composite pass draws
//! the finished frame into, with its format and its configuration.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use crate::acquire_status::AcquireStatus;
use crate::gpu_device::GpuDevice;
use crate::gpu_error::GpuError;
use crate::shown::Shown;
use crate::surface_state::SurfaceState;
use crate::surface_step::SurfaceStep;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The formats a frame is shown in: eight bits a channel with no gamma
/// step, in either byte order. The bytes of a frame are already what the
/// screen shows (the software present handed them over as they are), so
/// a format with a gamma step would encode them a second time.
const SHOWN_FORMATS: [wgpu::TextureFormat; 2] = [
  wgpu::TextureFormat::Bgra8Unorm,
  wgpu::TextureFormat::Rgba8Unorm,
];

/// How the surface hands its textures to the screen with VSync, which is
/// on by default (L5769; R582): one at each refresh, in order. Asking for a
/// texture waits for the screen, which keeps the pace of the frames, and no
/// frame tears.
///
/// `Fifo` and not `AutoVsync`, which may pick the mode that shows a late
/// frame at once and so tears it. Every GPU offers `Fifo`. The price is
/// that a window that is hidden while it has the focus may hold a frame up.
/// The app leaves that time out of the time of the world (R586).
const WAITING_MODE: wgpu::PresentMode = wgpu::PresentMode::Fifo;

/// The ways to show a frame without VSync, the best first (R586): the
/// newest frame at each refresh, which waits for nothing and does not tear,
/// and each frame at once, which tears. A surface that offers neither waits
/// for the screen all the same.
const FREE_MODES: [wgpu::PresentMode; 2] =
  [wgpu::PresentMode::Mailbox, wgpu::PresentMode::Immediate];

/// How the window system blends the surface with what is behind it: the
/// GPU backend picks, opaque where the surface offers it. The composite
/// pass writes an alpha of 1 in every pixel.
const ALPHA_MODE: wgpu::CompositeAlphaMode = wgpu::CompositeAlphaMode::Auto;

/// The frames the surface may hold between the request for a texture and
/// its showing. APPROX: our own choice, since the game rules give no
/// such number: 2 is the default of the GPU library, a balance between
/// delay and smoothness.
const FRAME_LATENCY: u32 = 2;

/// The reason given when the surface reports a request that is not valid
/// and the GPU backend adds no description.
const NO_DESCRIPTION: &str =
  "the GPU backend reported a request that is not valid and gave no \
   description";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The surface of the window and what it is configured with (lag stage
/// 27, the present to the window).
///
/// `show` is the one way a frame reaches the window. It configures the
/// surface when `SurfaceState` says it is stale, asks for the next
/// texture, lets the caller draw into it, and presents it. The texture
/// never leaves `show`, so the surface is never configured while one of
/// its textures is alive.
pub(crate) struct GpuSurface {
  /// The surface, or None only between the dropping of a lost surface
  /// and the making of its successor.
  surface: Option<wgpu::Surface<'static>>,
  /// The window the surface belongs to, kept to make the surface again
  /// after a loss.
  window: Arc<dyn wgpu::WindowHandle>,
  /// The colour format the surface is configured with, one of
  /// `SHOWN_FORMATS`.
  format: wgpu::TextureFormat,
  /// The ways of showing a frame that the surface offers.
  modes: Vec<wgpu::PresentMode>,
  /// Whether the frames wait for the screen (VSync, L5769).
  vsync: bool,
  /// The configuration in use, or None before the first one and after
  /// the surface was made again.
  config: Option<wgpu::SurfaceConfiguration>,
  /// When the surface is configured, and what follows from its answers.
  /// It holds the stale flag.
  state: SurfaceState,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuSurface {
  /// Makes the surface of `window` on `instance`. The instance holds
  /// the display the window belongs to.
  ///
  /// # Errors
  ///
  /// `GpuError::Surface` when the window system or the GPU backend
  /// refuses.
  pub(crate) fn create(
    instance: &wgpu::Instance,
    window: &Arc<dyn wgpu::WindowHandle>,
  ) -> Result<wgpu::Surface<'static>, GpuError> {
    let target =
      wgpu::SurfaceTarget::from_window_without_display(Arc::clone(window));
    instance.create_surface(target).map_err(GpuError::Surface)
  }

  /// The surface `surface` of `window`, to be drawn to by `gpu`, in a
  /// window of `size` (width, height) pixels. It is not configured yet:
  /// the first `show` does that.
  ///
  /// # Errors
  ///
  /// `GpuError::SurfaceFormat` when the surface offers none of
  /// `SHOWN_FORMATS`.
  pub(crate) fn new(
    gpu: &GpuDevice,
    window: Arc<dyn wgpu::WindowHandle>,
    surface: wgpu::Surface<'static>,
    size: (u32, u32),
  ) -> Result<GpuSurface, GpuError> {
    let (format, modes) = offered(gpu, &surface)?;
    Ok(GpuSurface {
      surface: Some(surface),
      window,
      format,
      modes,
      vsync: true,
      config: None,
      state: SurfaceState::new(size),
    })
  }

  /// Notes that the window is now `size` (width, height) pixels. The
  /// surface is only marked stale: the next `show` configures it, once,
  /// whatever the number of resizes before it.
  pub(crate) fn resize(&mut self, size: (u32, u32)) {
    self.state.resize(size);
  }

  /// Has the frames wait for the screen from the next one on, or not
  /// (VSync, L5769; R586). Only a change configures the surface again.
  pub(crate) fn set_vsync(&mut self, on: bool) {
    if self.vsync != on {
      self.vsync = on;
      self.state.change();
    }
  }

  /// Shows one frame in the window. `draw` is given the view of the
  /// surface's texture, its format, and its size (width, height) in
  /// pixels. It draws the frame into the view and submits it, and
  /// returns the time it spent uploading, which `Shown::Presented`
  /// carries. It is not called when no texture came.
  ///
  /// The surface is configured first when it is stale. A suboptimal
  /// texture is shown, and the configuration follows before the next
  /// frame. An outdated surface shows nothing and is configured before
  /// the next frame. A lost surface is made again and asked once more.
  /// A window with a zero side shows nothing.
  ///
  /// # Errors
  ///
  /// `GpuError::DeviceLost` when the device is lost,
  /// `GpuError::SurfaceConfigure` when the surface refuses its
  /// configuration, `GpuError::SurfaceLost` when the surface is lost
  /// again right after it was made again, `GpuError::SurfaceValidation`
  /// when the request for the texture or the present is not valid, and
  /// the errors of `create` and `new` when a lost surface cannot be
  /// made again.
  pub(crate) fn show(
    &mut self,
    gpu: &GpuDevice,
    draw: impl FnOnce(
      &wgpu::TextureView,
      wgpu::TextureFormat,
      (u32, u32),
    ) -> Duration,
  ) -> Result<Shown, GpuError> {
    gpu.check_lost()?;
    if !self.state.has_area() {
      return Ok(Shown::Skipped);
    }
    // A lost surface is made again once, so the loop runs twice at most:
    // a second loss before a texture came is `FailLost`.
    let texture = loop {
      self.configure(gpu)?;
      let surface = self.surface();
      let (current, raised) =
        gpu.validated(|| surface.get_current_texture());
      let (status, texture) = AcquireStatus::split(current);
      gpu.check_lost()?;
      if let Some(reason) = raised {
        return Err(GpuError::SurfaceValidation(reason));
      }
      match self.state.acquired(status) {
        SurfaceStep::Present => {
          break texture.expect("a texture comes with a good status");
        }
        SurfaceStep::Skip => return Ok(Shown::Skipped),
        SurfaceStep::Reconfigure => return Ok(Shown::Outdated),
        SurfaceStep::Recreate => self.remake(gpu)?,
        SurfaceStep::FailLost => return Err(GpuError::SurfaceLost),
        SurfaceStep::FailInvalid => {
          let reason = NO_DESCRIPTION.to_string();
          return Err(GpuError::SurfaceValidation(reason));
        }
      }
    };
    let config = self
      .config
      .as_ref()
      .expect("a texture comes from a configured surface only");
    let size = (config.width, config.height);
    let view = texture
      .texture
      .create_view(&wgpu::TextureViewDescriptor::default());
    let upload = draw(&view, self.format, size);
    let ((), raised) = gpu.validated(|| gpu.queue.present(texture));
    gpu.check_lost()?;
    if let Some(reason) = raised {
      return Err(GpuError::SurfaceValidation(reason));
    }
    Ok(Shown::Presented { upload })
  }

  /// The surface.
  ///
  /// # Panics
  ///
  /// When a lost surface was dropped and its successor could not be
  /// made. That failure is returned as an error, which ends the run, so
  /// nothing asks for the surface after it.
  fn surface(&self) -> &wgpu::Surface<'static> {
    self
      .surface
      .as_ref()
      .expect("the surface exists unless making it again failed")
  }

  /// Configures the surface when `SurfaceState` says it is stale and
  /// the window has an area, and does nothing otherwise. No texture of
  /// the surface is alive here: `show` holds none before it asks for
  /// one.
  ///
  /// # Errors
  ///
  /// `GpuError::SurfaceConfigure` when the surface refuses, and
  /// `GpuError::DeviceLost` when the device is lost.
  fn configure(&mut self, gpu: &GpuDevice) -> Result<(), GpuError> {
    let Some(size) = self.state.pending_size() else {
      return Ok(());
    };
    let mode = present_mode(self.vsync, &self.modes);
    let config = configuration(self.format, size, mode);
    let surface = self.surface();
    let ((), raised) =
      gpu.validated(|| surface.configure(&gpu.device, &config));
    gpu.check_lost()?;
    if let Some(reason) = raised {
      return Err(GpuError::SurfaceConfigure(reason));
    }
    self.config = Some(config);
    self.state.configured();
    Ok(())
  }

  /// Makes the surface again from the window, after a loss. The lost
  /// surface is dropped first, since a window carries one surface at a
  /// time. The new one has no configuration: `SurfaceState` marked it
  /// stale when it reported the loss.
  ///
  /// # Errors
  ///
  /// As for `create`, and `GpuError::SurfaceFormat` when the new
  /// surface offers none of `SHOWN_FORMATS`.
  fn remake(&mut self, gpu: &GpuDevice) -> Result<(), GpuError> {
    self.surface = None;
    self.config = None;
    let surface = GpuSurface::create(&gpu.instance, &self.window)?;
    (self.format, self.modes) = offered(gpu, &surface)?;
    self.surface = Some(surface);
    Ok(())
  }
}

impl fmt::Debug for GpuSurface {
  /// Writes every field but the window, whose handle has no text form.
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("GpuSurface")
      .field("surface", &self.surface)
      .field("format", &self.format)
      .field("modes", &self.modes)
      .field("vsync", &self.vsync)
      .field("config", &self.config)
      .field("state", &self.state)
      .finish_non_exhaustive()
  }
}

/// The format to show frames in on `surface`, drawn to by the adapter of
/// `gpu`, and the ways of showing a frame that it offers.
///
/// # Errors
///
/// As for `choose_format`.
fn offered(
  gpu: &GpuDevice,
  surface: &wgpu::Surface<'_>,
) -> Result<(wgpu::TextureFormat, Vec<wgpu::PresentMode>), GpuError> {
  let offered = surface.get_capabilities(&gpu.physical);
  let format = choose_format(&offered.formats)?;
  Ok((format, offered.present_modes))
}

/// The way to show frames on a surface that offers `modes`, with or
/// without VSync (L5769; R586).
fn present_mode(
  vsync: bool,
  modes: &[wgpu::PresentMode],
) -> wgpu::PresentMode {
  if vsync {
    return WAITING_MODE;
  }
  FREE_MODES
    .into_iter()
    .find(|mode| modes.contains(mode))
    .unwrap_or(WAITING_MODE)
}

/// The format to show frames in, among those a surface offers in its own
/// order of preference: the first that is one of `SHOWN_FORMATS`.
///
/// # Errors
///
/// `GpuError::SurfaceFormat` with the offered formats when none of them
/// is one of `SHOWN_FORMATS`. No other format is tried in its place.
fn choose_format(
  offered: &[wgpu::TextureFormat],
) -> Result<wgpu::TextureFormat, GpuError> {
  offered
    .iter()
    .copied()
    .find(|format| SHOWN_FORMATS.contains(format))
    .ok_or_else(|| GpuError::SurfaceFormat {
      offered: offered.to_vec(),
    })
}

/// The configuration of a surface of `format` in a window of `size`
/// (width, height) pixels that shows its frames as `mode` says: a target
/// of the composite pass and nothing else, since the surface's texture is
/// never read.
///
/// # Panics
///
/// When `size` has a zero side.
fn configuration(
  format: wgpu::TextureFormat,
  size: (u32, u32),
  mode: wgpu::PresentMode,
) -> wgpu::SurfaceConfiguration {
  assert!(
    size.0 > 0 && size.1 > 0,
    "a surface is not configured with a zero side: {size:?}"
  );
  wgpu::SurfaceConfiguration {
    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
    format,
    color_space: wgpu::SurfaceColorSpace::Auto,
    width: size.0,
    height: size.1,
    present_mode: mode,
    desired_maximum_frame_latency: FRAME_LATENCY,
    alpha_mode: ALPHA_MODE,
    view_formats: Vec::new(),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use wgpu::PresentMode as Mode;
  use wgpu::TextureFormat as Format;

  #[test]
  fn the_first_offered_format_without_a_gamma_step_is_chosen() {
    // The usual offer of a desktop surface: the gamma twin comes first.
    let usual = [Format::Bgra8UnormSrgb, Format::Bgra8Unorm];
    assert_eq!(choose_format(&usual).ok(), Some(Format::Bgra8Unorm));
    // The surface's own order decides between the two byte orders.
    let red_first =
      [Format::Rgba8UnormSrgb, Format::Rgba8Unorm, Format::Bgra8Unorm];
    assert_eq!(choose_format(&red_first).ok(), Some(Format::Rgba8Unorm));
    let blue_first = [Format::Bgra8Unorm, Format::Rgba8Unorm];
    assert_eq!(choose_format(&blue_first).ok(), Some(Format::Bgra8Unorm));
  }

  #[test]
  fn an_offer_without_such_a_format_is_an_error_that_lists_it() {
    let offer = [
      Format::Bgra8UnormSrgb,
      Format::Rgba8UnormSrgb,
      Format::Rgba16Float,
      Format::Rgb10a2Unorm,
    ];
    match choose_format(&offer) {
      Err(GpuError::SurfaceFormat { offered }) => {
        assert_eq!(offered, offer.to_vec());
      }
      other => panic!("expected SurfaceFormat, got {other:?}"),
    }
  }

  #[test]
  fn an_empty_offer_is_an_error() {
    match choose_format(&[]) {
      Err(GpuError::SurfaceFormat { offered }) => {
        assert!(offered.is_empty());
      }
      other => panic!("expected SurfaceFormat, got {other:?}"),
    }
  }

  #[test]
  fn the_shown_formats_have_no_gamma_step() {
    for format in SHOWN_FORMATS {
      assert!(!format.is_srgb(), "{format:?}");
    }
  }

  #[test]
  fn the_configuration_has_the_size_of_the_window() {
    let config = configuration(Format::Bgra8Unorm, (854, 480), Mode::Fifo);
    assert_eq!((config.width, config.height), (854, 480));
    assert_eq!(config.format, Format::Bgra8Unorm);
  }

  #[test]
  fn r582_the_configuration_is_a_plain_target_that_waits_for_the_screen() {
    let mode = present_mode(true, &[Mode::Mailbox, Mode::Fifo]);
    let config = configuration(Format::Rgba8Unorm, (1, 1), mode);
    assert_eq!(config.usage, wgpu::TextureUsages::RENDER_ATTACHMENT);
    assert_eq!(config.present_mode, wgpu::PresentMode::Fifo);
    assert_eq!(config.alpha_mode, wgpu::CompositeAlphaMode::Auto);
    assert_eq!(config.color_space, wgpu::SurfaceColorSpace::Auto);
    assert_eq!(config.desired_maximum_frame_latency, 2);
    assert!(config.view_formats.is_empty());
  }

  #[test]
  fn r586_without_vsync_the_best_offered_way_waits_for_nothing() {
    let all = [Mode::Fifo, Mode::Immediate, Mode::Mailbox];
    assert_eq!(present_mode(true, &all), Mode::Fifo);
    assert_eq!(present_mode(false, &all), Mode::Mailbox);
    let tears = [Mode::Fifo, Mode::Immediate];
    assert_eq!(present_mode(false, &tears), Mode::Immediate);
    assert_eq!(present_mode(false, &[Mode::Fifo]), Mode::Fifo);
  }

  #[test]
  #[should_panic(expected = "zero side")]
  fn a_configuration_with_a_zero_side_is_refused() {
    configuration(Format::Bgra8Unorm, (854, 0), Mode::Fifo);
  }
}
