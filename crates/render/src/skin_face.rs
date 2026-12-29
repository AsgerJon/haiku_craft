//! SkinFace: one face of a model box, drawn with a rectangle of texels of
//! a skin picture.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::potion_look::tint_texel;
use crate::skin::Skin;
use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The triangles a face is on the GPU: two, whatever its texel count.
pub(crate) const FACE_TRIANGLES: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One face of a model box in world space, with the texels it shows (lag
/// stage 16).
///
/// The face is recorded once. The GPU path draws it as two textured
/// triangles, and the CPU path fills one flat quad per solid texel, which
/// is the picture the game drew before the faces existed (R173). Each
/// solid texel shows its colour multiplied by `tint`, with `overlay`
/// blended in and then scaled by `light`. Texels with a hole alpha show
/// nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SkinFace {
  /// The corners in world space: top left, top right, bottom right, and
  /// bottom left, as seen from outside the box.
  pub(crate) corners: [Vec3; 4],
  /// The texel rectangle in the picture: column, row, width, and height.
  /// The width and the height are at least 1.
  pub(crate) rect: (u32, u32, u32, u32),
  /// The picture the texels come from.
  pub(crate) key: SkinKey,
  /// The brightness of the face, from its normal (R176) and from the light
  /// of its place (R572).
  pub(crate) light: f32,
  /// The colour blended over every texel and its opacity, or None.
  pub(crate) overlay: Option<(Rgb, f32)>,
  /// The colour every texel is multiplied by before the overlay is
  /// blended in, or None: the dye of leather and of wings, and the
  /// material of a trim (R565, R566).
  pub(crate) tint: Option<Rgb>,
  /// The texels of the picture to a 16th of a block when the shimmer of an
  /// enchanted piece lies over the face, else None (R590).
  pub(crate) glint: Option<u32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkinFace {
  /// The colour that the texel `argb` (0xAARRGGBB) shows on this face,
  /// or None when the texel is a hole.
  pub(crate) fn texel_colour(&self, argb: u32) -> Option<Rgb> {
    if !Skin::is_solid(argb) {
      return None;
    }
    let shown = match self.tint {
      Some(color) => tint_texel(argb, color),
      None => argb,
    };
    let base = Rgb::from_hex(shown & 0xFF_FF_FF);
    let tinted = match self.overlay {
      Some((rgb, alpha)) => base.lerp(rgb, alpha),
      None => base,
    };
    Some(tinted.scale(self.light))
  }

  /// The world corners of the texel at column `i` and row `j` of the
  /// face's rectangle, in the order of `corners`.
  ///
  /// # Panics
  ///
  /// When `i` or `j` is outside the rectangle.
  pub(crate) fn texel_quad(&self, i: u32, j: u32) -> [Vec3; 4] {
    let (_, _, tw, th) = self.rect;
    assert!(i < tw && j < th, "texel {i}, {j} is off a {tw} by {th} face");
    let [tl, tr, _, bl] = self.corners;
    let across = tr - tl;
    let down = bl - tl;
    let (s0, s1) = (
      f64::from(i) / f64::from(tw),
      f64::from(i + 1) / f64::from(tw),
    );
    let (t0, t1) = (
      f64::from(j) / f64::from(th),
      f64::from(j + 1) / f64::from(th),
    );
    let point = |s: f64, t: f64| tl + across * s + down * t;
    [point(s0, t0), point(s1, t0), point(s1, t1), point(s0, t1)]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A unit face in the plane z = 0, four texels wide and two tall.
  fn face(overlay: Option<(Rgb, f32)>, light: f32) -> SkinFace {
    SkinFace {
      corners: [
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.0),
      ],
      rect: (8, 16, 4, 2),
      key: SkinKey::Player,
      light,
      overlay,
      tint: None,
      glint: None,
    }
  }

  #[test]
  fn a_hole_texel_shows_nothing() {
    assert_eq!(face(None, 1.0).texel_colour(0x00_20_90_F0), None);
    assert_eq!(face(None, 1.0).texel_colour(0x7F_20_90_F0), None);
  }

  #[test]
  fn a_solid_texel_shows_its_colour_scaled_by_the_light() {
    let colour = face(None, 0.5).texel_colour(0xFF_20_90_F0);
    assert_eq!(colour, Some(Rgb::from_hex(0x20_90_F0).scale(0.5)));
  }

  #[test]
  fn the_overlay_is_blended_before_the_light() {
    let red = Rgb::from_hex(0xFF_00_00);
    let colour = face(Some((red, 0.5)), 0.5).texel_colour(0xFF_20_90_F0);
    let expected = Rgb::from_hex(0x20_90_F0).lerp(red, 0.5).scale(0.5);
    assert_eq!(colour, Some(expected));
  }

  #[test]
  fn r565_the_tint_multiplies_the_texel() {
    let dyed = SkinFace {
      tint: Some(Rgb::from_hex(0xA0_65_40)),
      ..face(None, 1.0)
    };
    // A white texel shows the tint itself, a grey one a darker shade.
    let white = dyed.texel_colour(0xFF_FF_FF_FF);
    assert_eq!(white, Some(Rgb::from_hex(0xA0_65_40)));
    let grey = dyed.texel_colour(0xFF_80_80_80);
    assert_eq!(grey, Some(Rgb::from_hex(0x50_33_20)));
    assert_eq!(dyed.texel_colour(0x00_FF_FF_FF), None, "a hole");
  }

  #[test]
  fn r565_the_tint_comes_before_the_overlay_and_the_light() {
    let (blue, red) = (Rgb::from_hex(0x00_00_FF), Rgb::from_hex(0xFF_00_00));
    let dyed = SkinFace {
      tint: Some(blue),
      ..face(Some((red, 0.5)), 0.5)
    };
    let colour = dyed.texel_colour(0xFF_FF_FF_FF);
    assert_eq!(colour, Some(blue.lerp(red, 0.5).scale(0.5)));
  }

  #[test]
  fn the_texel_quads_tile_the_face() {
    let f = face(None, 1.0);
    let first = f.texel_quad(0, 0);
    assert_eq!(first[0], Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(first[2], Vec3::new(0.25, 0.5, 0.0));
    let last = f.texel_quad(3, 1);
    assert_eq!(last[0], Vec3::new(0.75, 0.5, 0.0));
    assert_eq!(last[2], Vec3::new(1.0, 0.0, 0.0));
  }

  #[test]
  #[should_panic(expected = "is off a 4 by 2 face")]
  fn a_texel_outside_the_face_is_refused() {
    face(None, 1.0).texel_quad(4, 0);
  }
}
