//! GlintMarks: over which texels of the overlay the shimmer of enchanted
//! items lies, and how strong (R590).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The strength of a mark with nothing over it, 255.
const FULL: u8 = 255;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The marks of the shimmer in an overlay (R590).
///
/// The painter marks the texels of the icon of an enchanted item, once,
/// when the icon is painted: the opaque ones in full, and one that covers
/// a part of its pixel, as at the edge of an icon at scale 1, by its alpha.
/// The light that moves over them is added when the overlay is laid over
/// the frame, so a frame in which only the shimmer moves paints nothing.
/// What is painted over an icon later, as its count, a tooltip or a
/// darkened screen, weakens or removes its marks.
#[derive(Clone, Debug)]
pub(crate) struct GlintMarks {
  /// The width and the height of the overlay in texels.
  size: (u32, u32),
  /// The strength at each texel, row by row, from 0 for none. It is empty
  /// until the first texel is marked.
  strength: Vec<u8>,
  /// The first row with a mark and the row after the last one, or None
  /// while there is no mark. The rows outside hold none.
  rows: Option<(u32, u32)>,
  /// The pixels of a canvas unit of the painter that marked last.
  scale: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GlintMarks {
  /// No marks, for an overlay of `width` by `height` texels.
  pub(crate) fn new(width: u32, height: u32) -> GlintMarks {
    GlintMarks {
      size: (width, height),
      strength: Vec::new(),
      rows: None,
      scale: 1,
    }
  }

  /// Takes every mark away.
  pub(crate) fn clear(&mut self) {
    if let Some((first, end)) = self.rows.take() {
      let span = self.span(first, end);
      self.strength[span].fill(0);
    }
  }

  /// Marks the texel at column `x` and row `y`, which a painter with
  /// `scale` pixels to a canvas unit has just painted with a colour of the
  /// alpha `strength`. That paint has weakened the mark that was there
  /// (`cover`), and what is left of it stays: the marks of two layers of an
  /// icon lie over each other as their colours do.
  ///
  /// # Panics
  ///
  /// When the texel is outside the overlay.
  pub(crate) fn mark(&mut self, x: u32, y: u32, scale: u32, strength: u8) {
    let (width, height) = self.size;
    assert!(x < width && y < height, "({x}, {y}) is outside the overlay");
    if self.strength.is_empty() {
      self.strength = vec![0; width as usize * height as usize];
    }
    let mark = &mut self.strength[y as usize * width as usize + x as usize];
    *mark = mark.saturating_add(strength);
    self.rows = match self.rows {
      Some((first, end)) => Some((first.min(y), end.max(y + 1))),
      None => Some((y, y + 1)),
    };
    self.scale = scale;
  }

  /// Weakens the mark at `index` (row times width plus column) by a colour
  /// of the alpha `alpha`, 0 to 255, that is painted over it.
  pub(crate) fn cover(&mut self, index: usize, alpha: u32) {
    if self.rows.is_none() {
      return;
    }
    let mark = &mut self.strength[index];
    if *mark > 0 {
      let left = u32::from(*mark) * (u32::from(FULL) - alpha);
      *mark = (left / u32::from(FULL)) as u8;
    }
  }

  /// Halves every mark, as a darkened screen halves what is under it.
  pub(crate) fn halve(&mut self) {
    if let Some((first, end)) = self.rows {
      let span = self.span(first, end);
      for mark in &mut self.strength[span] {
        *mark /= 2;
      }
    }
  }

  /// The first row with a mark and the row after the last one, or None
  /// when no texel is marked.
  pub(crate) fn rows(&self) -> Option<(u32, u32)> {
    self.rows
  }

  /// The strengths of the rows from `first` to before `end`, row by row.
  ///
  /// # Panics
  ///
  /// When no texel has been marked yet, or `end` is past the overlay.
  pub(crate) fn strengths(&self, first: u32, end: u32) -> &[u8] {
    &self.strength[self.span(first, end)]
  }

  /// The pixels of a canvas unit of the painter that marked last.
  pub(crate) fn scale(&self) -> u32 {
    self.scale
  }

  /// Where the rows from `first` to before `end` lie in `strength`.
  fn span(&self, first: u32, end: u32) -> std::ops::Range<usize> {
    let width = self.size.0 as usize;
    first as usize * width..end as usize * width
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r590_marks_grow_by_rows_and_go_with_the_picture() {
    let mut marks = GlintMarks::new(4, 6);
    assert_eq!(marks.rows(), None);
    marks.cover(3, 255);
    marks.halve();
    assert_eq!(marks.rows(), None, "there is nothing to cover");
    marks.mark(1, 3, 2, FULL);
    marks.mark(2, 1, 3, FULL);
    assert_eq!((marks.rows(), marks.scale()), (Some((1, 4)), 3));
    let wanted = [0, 0, 255, 0, 0, 0, 0, 0, 0, 255, 0, 0];
    assert_eq!(marks.strengths(1, 4), wanted);
    marks.clear();
    assert_eq!(marks.rows(), None);
    assert!(marks.strengths(0, 6).iter().all(|&mark| mark == 0));
  }

  #[test]
  fn r590_what_is_painted_over_a_mark_weakens_it() {
    let mut marks = GlintMarks::new(3, 1);
    for x in 0..3 {
      marks.mark(x, 0, 1, FULL);
    }
    marks.cover(0, 255);
    marks.cover(1, 0x80);
    assert_eq!(marks.strengths(0, 1), [0, 127, 255]);
    marks.halve();
    assert_eq!(marks.strengths(0, 1), [0, 63, 127]);
  }

  #[test]
  fn r590_a_mark_is_as_strong_as_the_colour_over_it() {
    let mut marks = GlintMarks::new(2, 1);
    // An edge that covers half of its pixel, over nothing and over an
    // opaque texel of the same icon.
    marks.mark(0, 0, 1, 0x80);
    marks.mark(1, 0, 1, FULL);
    marks.cover(1, 0x80);
    marks.mark(1, 0, 1, 0x80);
    assert_eq!(marks.strengths(0, 1), [0x80, FULL]);
  }
}
