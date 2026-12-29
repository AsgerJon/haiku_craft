//! WorldShot: the world of one frame, of which the picture of a saved world
//! is made (R606).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::framebuffer::Framebuffer;
use crate::gpu_error::GpuError;
use crate::gpu_picture::GpuPicture;
use crate::pack_image::PackImage;
use crate::world_picture::picture_of;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The world of one frame without the hand, the screen effects, the HUD and
/// the screens (`Renderer::keep_world`).
///
/// The slow part, the reading and the scaling of some two million pixels, or
/// of eight in a 4K window (R706), is done by `picture`, on whatever thread
/// that is called.
#[derive(Debug)]
pub struct WorldShot {
  /// The width and the height in pixels.
  size: (u32, u32),
  /// The colours as `0x00RRGGBB`, row by row, of a frame that was drawn on
  /// the CPU. Empty while `copy` has them.
  colours: Vec<u32>,
  /// The copy of a frame that was drawn on the GPU, ready to be read.
  copy: Option<GpuPicture>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WorldShot {
  /// The world as it stands in `frame`, on the CPU path.
  pub(crate) fn of_frame(frame: &Framebuffer) -> WorldShot {
    WorldShot {
      size: (frame.width, frame.height),
      colours: frame.color.clone(),
      copy: None,
    }
  }

  /// The world that `copy` holds, on the GPU path.
  pub(crate) fn of_copy(copy: GpuPicture) -> WorldShot {
    WorldShot {
      size: copy.size(),
      colours: Vec::new(),
      copy: Some(copy),
    }
  }

  /// The picture of the saved world: the middle of the frame in 16 to 9,
  /// scaled down by averages.
  ///
  /// It takes some 10 ms for a frame of 1920 by 1080, by estimate, so it is
  /// for a thread that no frame waits for.
  ///
  /// # Errors
  ///
  /// When the copy of the GPU cannot be read.
  pub fn picture(self) -> Result<PackImage, GpuError> {
    let colours = match self.copy {
      Some(copy) => copy.read()?,
      None => self.colours,
    };
    let wide = self.size.0;
    Ok(picture_of(self.size, |x, y| {
      colours[(y * wide + x) as usize]
    }))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Rgb;

  #[test]
  fn r606_the_picture_of_a_frame_shows_its_colours_in_their_places() {
    let mut frame = Framebuffer::new(320, 180);
    frame.clear(Rgb::from_hex(0x20_40_60));
    // The right half is another colour.
    for (index, colour) in frame.color.iter_mut().enumerate() {
      if index % 320 >= 160 {
        *colour = 0x00_80_90_A0;
      }
    }
    let shot = WorldShot::of_frame(&frame);
    let picture = shot.picture().expect("it is on the CPU");
    let (wide, high) = (picture.width(), picture.height());
    assert_eq!((wide, high), (256, 144));
    assert_eq!(picture.texel(0, 0), 0xFF_20_40_60);
    assert_eq!(picture.texel(127, 143), 0xFF_20_40_60);
    assert_eq!(picture.texel(128, 0), 0xFF_80_90_A0);
    assert_eq!(picture.texel(255, 143), 0xFF_80_90_A0);
  }

  #[test]
  fn r606_a_shot_goes_to_another_thread() {
    fn goes<T: Send>(_: &T) {}
    let shot = WorldShot::of_frame(&Framebuffer::new(1, 1));
    goes(&shot);
  }
}
