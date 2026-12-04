//! GpuDevice: the adapter, device, and queue the GPU world draws with.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::{Arc, Mutex};

use crate::adapter_report::AdapterReport;
use crate::gpu_error::GpuError;
use crate::gpu_surface::GpuSurface;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The label of the device, shown in GPU debuggers.
const DEVICE_LABEL: &str = "haiku_craft";

/// The panic message when the note of a lost device cannot be read: a
/// thread panicked while it held the note, which nothing here does.
const LOST_NOTE_MESSAGE: &str =
  "no thread panics while it holds the note of a lost device";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The GPU the world is drawn on, with its queue (architecture section 8).
///
/// Built once when the window opens. `new` needs no surface: the frame is
/// drawn to a texture and read back. `for_window` makes the surface of a
/// window first and takes an adapter that can draw to it, so the frame
/// goes straight to the window (lag stage 27, the present to the window).
#[derive(Debug)]
pub(crate) struct GpuDevice {
  /// The logical device that creates resources and pipelines.
  pub(crate) device: wgpu::Device,
  /// The queue that runs the submitted command buffers in order.
  pub(crate) queue: wgpu::Queue,
  /// The adapter that was chosen, for the debug overlay and errors.
  pub(crate) adapter: AdapterReport,
  /// The instance the adapter came from. A lost surface is made again
  /// on it.
  pub(crate) instance: wgpu::Instance,
  /// The adapter itself, which is asked what formats a surface offers.
  pub(crate) physical: wgpu::Adapter,
  /// Why the device was lost, once it is. The device's callback writes
  /// it, and `check_lost` turns it into an error.
  lost: Arc<Mutex<Option<String>>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuDevice {
  /// Opens the high-performance adapter and a device on it.
  ///
  /// # Errors
  ///
  /// When no adapter is available, or the adapter cannot create a
  /// device.
  pub(crate) fn new() -> Result<GpuDevice, GpuError> {
    let instance = wgpu::Instance::new(
      wgpu::InstanceDescriptor::new_without_display_handle(),
    );
    let options = wgpu::RequestAdapterOptions {
      power_preference: wgpu::PowerPreference::HighPerformance,
      ..Default::default()
    };
    let adapter = pollster::block_on(instance.request_adapter(&options))
      .map_err(GpuError::Adapter)?;
    GpuDevice::open(instance, adapter)
  }

  /// Opens the high-performance adapter that can draw to `window`, a
  /// device on it, and the surface of the window, which is `size`
  /// (width, height) pixels.
  ///
  /// `display` is the connection to the window system that the window
  /// belongs to. The instance gets it, and the surface is made from the
  /// window alone, so the two can never name different displays.
  ///
  /// # Errors
  ///
  /// When the surface cannot be made, no adapter can draw to it, the
  /// adapter cannot create a device, or the surface offers no format
  /// that shows a frame as it is.
  pub(crate) fn for_window(
    display: Box<dyn wgpu::wgt::WgpuHasDisplayHandle>,
    window: Arc<dyn wgpu::WindowHandle>,
    size: (u32, u32),
  ) -> Result<(GpuDevice, GpuSurface), GpuError> {
    let instance = wgpu::Instance::new(
      wgpu::InstanceDescriptor::new_with_display_handle(display),
    );
    let surface = GpuSurface::create(&instance, &window)?;
    let options = wgpu::RequestAdapterOptions {
      power_preference: wgpu::PowerPreference::HighPerformance,
      compatible_surface: Some(&surface),
      ..Default::default()
    };
    let adapter = pollster::block_on(instance.request_adapter(&options))
      .map_err(GpuError::Adapter)?;
    let gpu = GpuDevice::open(instance, adapter)?;
    let surface = GpuSurface::new(&gpu, window, surface, size)?;
    Ok((gpu, surface))
  }

  /// Opens a device on `adapter`, which came from `instance`, and has
  /// the device note why it was lost, should that happen.
  ///
  /// # Errors
  ///
  /// When the adapter cannot create a device.
  fn open(
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
  ) -> Result<GpuDevice, GpuError> {
    let info = adapter.get_info();
    let report = AdapterReport {
      name: info.name,
      backend: format!("{:?}", info.backend),
      device_type: format!("{:?}", info.device_type),
      driver: info.driver,
    };
    let descriptor = wgpu::DeviceDescriptor {
      label: Some(DEVICE_LABEL),
      ..Default::default()
    };
    let (device, queue) =
      pollster::block_on(adapter.request_device(&descriptor))
        .map_err(GpuError::Device)?;
    let lost = Arc::new(Mutex::new(None));
    let note = Arc::clone(&lost);
    device.set_device_lost_callback(move |reason, message| {
      let mut held = note.lock().expect(LOST_NOTE_MESSAGE);
      *held = Some(format!("{reason:?}: {message}"));
    });
    Ok(GpuDevice {
      device,
      queue,
      adapter: report,
      instance,
      physical: adapter,
      lost,
    })
  }

  /// Fails when the device was lost, with the reason the GPU backend
  /// gave. A lost device draws nothing more, so the run cannot go on.
  ///
  /// # Errors
  ///
  /// `GpuError::DeviceLost` once the device's callback has reported the
  /// loss.
  pub(crate) fn check_lost(&self) -> Result<(), GpuError> {
    let held = self.lost.lock().expect(LOST_NOTE_MESSAGE);
    match held.as_ref() {
      Some(reason) => Err(GpuError::DeviceLost(reason.clone())),
      None => Ok(()),
    }
  }

  /// Runs `work` and returns its value with the text of the validation
  /// error that the device raised during it, if it raised one.
  ///
  /// Without this an error of that kind panics inside the GPU backend.
  /// The calls on the window's surface are run through it, so that their
  /// refusal is an error the caller can report. Errors of other kinds
  /// (out of memory, internal) still panic there.
  pub(crate) fn validated<T>(
    &self,
    work: impl FnOnce() -> T,
  ) -> (T, Option<String>) {
    let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
    let value = work();
    let raised = pollster::block_on(scope.pop());
    (value, raised.map(|err| err.to_string()))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
