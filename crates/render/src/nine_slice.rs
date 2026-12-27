//! NineSlice: how a widget picture of a resource pack is laid over a
//! rectangle of another size (spec 11.7.2, Spec 12.1.3; R569).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use serde_json::Value;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The scaling type that the loader reads from the file beside a widget
/// picture. Faithful's buttons, sliders and text fields all name it
/// (R569).
const NINE_SLICE: &str = "nine_slice";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a widget picture is laid over a rectangle of another size: the
/// borders keep their size at the edges of the rectangle, and the middle
/// fills what is left between them (R569).
///
/// The sizes are in canvas units, as the file `<picture>.png.mcmeta` of
/// the pack gives them under `gui.scaling`. The picture may hold any
/// number of texels to a unit: Faithful's button is 400 by 40 texels for
/// 200 by 20 units.
///
/// APPROX: the files name the borders and no rule for the middle, so the
/// middle is repeated from its start and never stretched, which keeps
/// the texels of the picture whole. A rectangle that is smaller than the
/// two borders of a side takes half of it from each end of the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NineSlice {
  /// The width of the whole picture in canvas units.
  width: u32,
  /// The height of the whole picture in canvas units.
  height: u32,
  /// The width of the left border in canvas units.
  left: u32,
  /// The height of the top border in canvas units.
  top: u32,
  /// The width of the right border in canvas units.
  right: u32,
  /// The height of the bottom border in canvas units.
  bottom: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NineSlice {
  /// The scaling that the file `meta` beside a picture describes, or
  /// None when it describes no scaling of this kind. The picture is then
  /// stretched as a whole (`fit_axis`).
  ///
  /// The file is JSON. `gui.scaling.type` is `nine_slice`,
  /// `gui.scaling.width` and `height` are the size of the picture in
  /// canvas units, and `gui.scaling.border` is one number for all four
  /// sides or an object with `left`, `top`, `right` and `bottom`.
  ///
  /// # Errors
  ///
  /// The reason, when the file is not JSON, a size or a border is
  /// missing or no whole number, or the borders of a side leave no
  /// middle between them.
  pub(crate) fn from_meta(meta: &[u8]) -> Result<Option<NineSlice>, String> {
    let meta: Value =
      serde_json::from_slice(meta).map_err(|err| err.to_string())?;
    let Some(scaling) = meta.get("gui").and_then(|gui| gui.get("scaling"))
    else {
      return Ok(None);
    };
    if scaling.get("type").and_then(Value::as_str) != Some(NINE_SLICE) {
      return Ok(None);
    }
    let width = units_of(scaling, "width")?;
    let height = units_of(scaling, "height")?;
    let border = scaling
      .get("border")
      .ok_or_else(|| "the scaling names no border".to_string())?;
    let [left, top, right, bottom] = if border.is_object() {
      [
        units_of(border, "left")?,
        units_of(border, "top")?,
        units_of(border, "right")?,
        units_of(border, "bottom")?,
      ]
    } else {
      [whole_units(border)?; 4]
    };
    let across = u64::from(left) + u64::from(right);
    let down = u64::from(top) + u64::from(bottom);
    if across >= u64::from(width) || down >= u64::from(height) {
      return Err(format!(
        "the borders leave no middle in {width} by {height} units"
      ));
    }
    Ok(Some(NineSlice {
      width,
      height,
      left,
      top,
      right,
      bottom,
    }))
  }

  /// The width of the whole picture in canvas units.
  pub(crate) fn width(&self) -> u32 {
    self.width
  }

  /// The column of a picture `texels` wide that each pixel across a
  /// rectangle of `span` canvas units shows, from the left, with `scale`
  /// pixels to a unit.
  pub(crate) fn columns(
    &self,
    span: u32,
    scale: u32,
    texels: u32,
  ) -> Vec<u32> {
    slice_axis(span, scale, texels, [self.width, self.left, self.right])
  }

  /// The row of a picture `texels` high that each pixel down a rectangle
  /// of `span` canvas units shows, from the top, with `scale` pixels to
  /// a unit.
  pub(crate) fn rows(&self, span: u32, scale: u32, texels: u32) -> Vec<u32> {
    slice_axis(span, scale, texels, [self.height, self.top, self.bottom])
  }
}

/// The texel of a picture `texels` long that each pixel along a side of
/// `span` canvas units shows when the whole picture is stretched over
/// the side, with `scale` pixels to a unit. Each pixel takes the texel
/// under its centre, as `GuiPainter::blit_fit` does (R206). APPROX: this
/// is how a picture is laid whose pack names no scaling for it (R569).
pub(crate) fn fit_axis(span: u32, scale: u32, texels: u32) -> Vec<u32> {
  let pixels = u64::from(span) * u64::from(scale);
  (0..pixels)
    .map(|pixel| ((2 * pixel + 1) * u64::from(texels) / (2 * pixels)) as u32)
    .collect()
}

/// The texel of a picture `texels` long that each pixel along a side of
/// `span` canvas units shows, with `scale` pixels to a unit, when the
/// picture is `whole` units long with a border of `lead` units at its
/// start and of `trail` units at its end.
///
/// Positions are counted in halves of a pixel, so that the centre of a
/// pixel is a whole number. The caller holds `lead + trail < whole`.
fn slice_axis(
  span: u32,
  scale: u32,
  texels: u32,
  [whole, lead, trail]: [u32; 3],
) -> Vec<u32> {
  let unit = 2 * u64::from(scale);
  let span = u64::from(span);
  let (whole, lead, trail) =
    (u64::from(whole), u64::from(lead), u64::from(trail));
  let near = lead.min(span / 2);
  let far = trail.min(span - near);
  let period = (whole - lead - trail) * unit;
  (0..span * u64::from(scale))
    .map(|pixel| {
      let at = 2 * pixel + 1;
      let from = if at < near * unit {
        at
      } else if at >= (span - far) * unit {
        // Counted back from the end of the picture.
        whole * unit - (span * unit - at)
      } else {
        lead * unit + (at - near * unit) % period
      };
      (from * u64::from(texels) / (whole * unit)) as u32
    })
    .collect()
}

/// The whole number of canvas units that `value` holds.
///
/// # Errors
///
/// The reason, when it is no whole number that fits.
fn whole_units(value: &Value) -> Result<u32, String> {
  value
    .as_u64()
    .and_then(|units| u32::try_from(units).ok())
    .ok_or_else(|| format!("{value} is no whole number of units"))
}

/// The whole number of canvas units under `key` of the JSON object
/// `object`.
///
/// # Errors
///
/// The reason, when the key is missing or holds no whole number.
fn units_of(object: &Value, key: &str) -> Result<u32, String> {
  let value = object
    .get(key)
    .ok_or_else(|| format!("the scaling names no {key}"))?;
  whole_units(value)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The scaling file of Faithful's button: 200 by 20 units with borders
  /// of 20 at the sides and 4 above and below.
  const BUTTON_META: &str = r#"{
    "gui": {
      "scaling": {
        "type": "nine_slice",
        "width": 200,
        "height": 20,
        "border": { "left": 20, "top": 4, "right": 20, "bottom": 4 }
      }
    }
  }"#;

  /// The scaling that `BUTTON_META` describes.
  fn button() -> NineSlice {
    NineSlice::from_meta(BUTTON_META.as_bytes())
      .expect("the file reads")
      .expect("the file describes a scaling")
  }

  #[test]
  fn r569_a_scaling_file_gives_the_size_and_the_four_borders() {
    let expected = NineSlice {
      width: 200,
      height: 20,
      left: 20,
      top: 4,
      right: 20,
      bottom: 4,
    };
    assert_eq!(button(), expected);
    assert_eq!(button().width(), 200);
  }

  #[test]
  fn r569_one_border_number_stands_for_all_four_sides() {
    // The scaling file of Faithful's text field.
    let meta = r#"{"gui": {"scaling": {"type": "nine_slice",
      "width": 200, "height": 20, "border": 1}}}"#;
    let slice = NineSlice::from_meta(meta.as_bytes())
      .expect("the file reads")
      .expect("the file describes a scaling");
    assert_eq!((slice.left, slice.top), (1, 1));
    assert_eq!((slice.right, slice.bottom), (1, 1));
  }

  #[test]
  fn r569_a_file_without_this_scaling_describes_none() {
    let animation = br#"{"animation": {"frametime": 2}}"#;
    assert_eq!(NineSlice::from_meta(animation), Ok(None));
    let stretch = br#"{"gui": {"scaling": {"type": "stretch"}}}"#;
    assert_eq!(NineSlice::from_meta(stretch), Ok(None));
  }

  #[test]
  fn r569_a_file_that_does_not_read_gives_its_reason() {
    assert!(NineSlice::from_meta(b"junk").is_err());
    let no_border = br#"{"gui": {"scaling": {"type": "nine_slice",
      "width": 200, "height": 20}}}"#;
    let reason = NineSlice::from_meta(no_border).expect_err("no border");
    assert!(reason.contains("border"), "{reason}");
    let no_middle = br#"{"gui": {"scaling": {"type": "nine_slice",
      "width": 8, "height": 20, "border": 4}}}"#;
    let reason = NineSlice::from_meta(no_middle).expect_err("no middle");
    assert!(reason.contains("middle"), "{reason}");
  }

  #[test]
  fn r569_a_rectangle_of_the_pictures_size_shows_every_texel_once() {
    // 400 texels over 200 units at 2 pixels to a unit.
    let columns = button().columns(200, 2, 400);
    assert_eq!(columns, (0..400).collect::<Vec<u32>>());
    let rows = button().rows(20, 2, 40);
    assert_eq!(rows, (0..40).collect::<Vec<u32>>());
  }

  #[test]
  fn r569_a_narrower_rectangle_keeps_both_borders_and_cuts_the_middle() {
    // One texel to a unit and one pixel to a unit: 100 units show the
    // left border, the first 60 units of the middle, and the right
    // border.
    let columns = button().columns(100, 1, 200);
    let expected: Vec<u32> = (0..80).chain(180..200).collect();
    assert_eq!(columns, expected);
  }

  #[test]
  fn r569_a_wider_rectangle_repeats_the_middle_from_its_start() {
    let columns = button().columns(300, 1, 200);
    assert_eq!(columns.len(), 300);
    assert_eq!(columns[19], 19, "the end of the left border");
    assert_eq!(columns[20], 20, "the start of the middle");
    assert_eq!(columns[179], 179, "the end of the middle");
    assert_eq!(columns[180], 20, "the middle starts again");
    assert_eq!(columns[279], 119, "the last column of the middle");
    assert_eq!(columns[280], 180, "the start of the right border");
    assert_eq!(columns[299], 199, "the last column of the picture");
  }

  #[test]
  fn r569_a_rectangle_smaller_than_the_borders_takes_half_from_each() {
    // A recipe button of 18 units from a button with borders of 20.
    let columns = button().columns(18, 1, 200);
    let expected: Vec<u32> = (0..9).chain(191..200).collect();
    assert_eq!(columns, expected);
  }

  #[test]
  fn r569_a_picture_at_twice_the_size_gives_the_texel_under_the_centre() {
    // 400 texels for 200 units, shown at one pixel to a unit: each
    // pixel takes the second texel of its pair.
    let columns = button().columns(200, 1, 400);
    assert_eq!(&columns[..3], &[1, 3, 5]);
    assert_eq!(columns[199], 399);
  }

  #[test]
  fn r569_a_whole_picture_is_stretched_over_the_side() {
    assert_eq!(fit_axis(4, 1, 2), vec![0, 0, 1, 1]);
    assert_eq!(fit_axis(2, 1, 4), vec![1, 3]);
    assert_eq!(fit_axis(2, 2, 4), vec![0, 1, 2, 3]);
    assert!(fit_axis(0, 2, 4).is_empty());
  }
}
