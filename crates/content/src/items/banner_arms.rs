//! BannerArms: what a banner or a shield shows, a field and the layers on it
//! (6.10.1, L2737; R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, Codec, CodecError};

use crate::{BannerLayer, BannerPattern, DyeColor};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most layers that lie on one field (L2740).
pub const MAX_BANNER_LAYERS: usize = 6;

/// Field name for a colour code that no dye has.
const DYE_FIELD: &str = "banner dye";

/// Field name for a pattern code that no pattern has.
const PATTERN_FIELD: &str = "banner pattern";

/// Field name for a number of layers above the most.
const COUNT_FIELD: &str = "banner layer count";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The arms of a banner or of a shield: the colour of the field and the
/// layers over it, from the lowest to the topmost.
///
/// It is small and is copied, so that a picture can be looked up by it in
/// every frame without a list being made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BannerArms {
  /// The colour of the bare cloth.
  pub field: DyeColor,
  /// The layers, the filled places first.
  layers: [Option<BannerLayer>; MAX_BANNER_LAYERS],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BannerArms {
  /// The bare field of `field`, without a layer.
  pub fn plain(field: DyeColor) -> BannerArms {
    BannerArms {
      field,
      layers: [None; MAX_BANNER_LAYERS],
    }
  }

  /// The layers from the lowest to the topmost.
  pub fn layers(&self) -> impl Iterator<Item = BannerLayer> + '_ {
    self.layers.iter().flatten().copied()
  }

  /// How many layers there are, 0 to `MAX_BANNER_LAYERS`.
  pub fn count(&self) -> usize {
    self.layers().count()
  }

  /// Whether the field is bare.
  pub fn is_plain(&self) -> bool {
    self.layers[0].is_none()
  }

  /// Whether no further layer has room (L2740).
  pub fn is_full(&self) -> bool {
    self.count() == MAX_BANNER_LAYERS
  }

  /// The same arms with `layer` over all the others.
  ///
  /// # Panics
  ///
  /// When the arms are full.
  pub fn with_layer(mut self, layer: BannerLayer) -> BannerArms {
    let free = self.count();
    assert!(
      free < MAX_BANNER_LAYERS,
      "a banner holds at most {MAX_BANNER_LAYERS} layers"
    );
    self.layers[free] = Some(layer);
    self
  }

  /// The same arms without their topmost layer. A bare field stays as it is.
  pub fn without_last(mut self) -> BannerArms {
    if let Some(last) = self.count().checked_sub(1) {
      self.layers[last] = None;
    }
    self
  }
}

/// The disk form: the code of the field's colour, the number of layers, and
/// for each layer the code of its pattern and that of its colour, a byte
/// each (R652). The code of a colour is its place in `DyeColor::ALL`.
impl Codec for BannerArms {
  fn encode(&self, w: &mut BinWriter) {
    w.u8(dye_code(self.field));
    let count = u8::try_from(self.count()).expect("6 layers fit a u8");
    w.u8(count);
    for layer in self.layers() {
      w.u8(layer.pattern.code());
      w.u8(dye_code(layer.dye));
    }
  }

  fn decode(r: &mut BinReader<'_>) -> Result<BannerArms, CodecError> {
    let mut arms = BannerArms::plain(read_dye(r)?);
    let count = r.u8()?;
    if usize::from(count) > MAX_BANNER_LAYERS {
      return Err(CodecError::InvalidValue {
        what: COUNT_FIELD,
        value: u64::from(count),
      });
    }
    for _ in 0..count {
      let code = r.u8()?;
      let pattern =
        BannerPattern::from_code(code).ok_or(CodecError::InvalidValue {
          what: PATTERN_FIELD,
          value: u64::from(code),
        })?;
      let dye = read_dye(r)?;
      arms = arms.with_layer(BannerLayer { pattern, dye });
    }
    Ok(arms)
  }
}

/// The disk code of `dye`: its place in `DyeColor::ALL`.
///
/// # Panics
///
/// When `ALL` does not list the dye, which cannot happen.
fn dye_code(dye: DyeColor) -> u8 {
  let index = DyeColor::ALL
    .iter()
    .position(|d| *d == dye)
    .expect("every dye is listed in ALL");
  u8::try_from(index).expect("16 dyes fit a u8")
}

/// Reads the code of a colour.
///
/// # Errors
///
/// Any reader error; `InvalidValue` for a code that no dye has.
fn read_dye(r: &mut BinReader<'_>) -> Result<DyeColor, CodecError> {
  let code = r.u8()?;
  DyeColor::ALL.get(usize::from(code)).copied().ok_or(
    CodecError::InvalidValue {
      what: DYE_FIELD,
      value: u64::from(code),
    },
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A layer of `pattern` in `dye`.
  fn layer(pattern: BannerPattern, dye: DyeColor) -> BannerLayer {
    BannerLayer { pattern, dye }
  }

  /// A red field with a white chevron under a black border.
  fn red() -> BannerArms {
    BannerArms::plain(DyeColor::Red)
      .with_layer(layer(BannerPattern::Chevron, DyeColor::White))
      .with_layer(layer(BannerPattern::Bordure, DyeColor::Black))
  }

  /// What `bytes` are read as.
  fn read(bytes: &[u8]) -> Result<BannerArms, CodecError> {
    BannerArms::decode(&mut BinReader::new(bytes))
  }

  #[test]
  fn r652_layers_are_added_and_taken_off_at_the_top() {
    let arms = red();
    let seen: Vec<BannerPattern> =
      arms.layers().map(|l| l.pattern).collect();
    assert_eq!(seen, [BannerPattern::Chevron, BannerPattern::Bordure]);
    assert_eq!(arms.count(), 2);
    let less = arms.without_last();
    assert_eq!(less.count(), 1);
    assert!(!less.is_plain());
    let bare = less.without_last();
    assert_eq!(bare, BannerArms::plain(DyeColor::Red));
    assert_eq!(bare.without_last(), bare, "a bare field stays bare");
  }

  #[test]
  fn r652_six_layers_are_full() {
    let mut arms = BannerArms::plain(DyeColor::Blue);
    for dye in &DyeColor::ALL[..MAX_BANNER_LAYERS] {
      assert!(!arms.is_full());
      arms = arms.with_layer(layer(BannerPattern::Fess, *dye));
    }
    assert!(arms.is_full(), "L2740");
  }

  #[test]
  #[should_panic(expected = "at most 6 layers")]
  fn r652_a_seventh_layer_is_refused() {
    let mut arms = BannerArms::plain(DyeColor::Blue);
    for _ in 0..=MAX_BANNER_LAYERS {
      arms = arms.with_layer(layer(BannerPattern::Fess, DyeColor::Red));
    }
  }

  #[test]
  fn r652_the_bytes_are_the_field_the_count_and_the_pairs() {
    let mut w = BinWriter::new();
    red().encode(&mut w);
    let bytes = w.into_bytes();
    // Red is the dye 14, Chevron the pattern 15, White 0, Bordure 29 and
    // Black 15.
    assert_eq!(bytes, [14, 2, 15, 0, 29, 15]);
    assert_eq!(read(&bytes), Ok(red()));
    let bare = BannerArms::plain(DyeColor::White);
    assert_eq!(read(&[0, 0]), Ok(bare));
  }

  #[test]
  fn r652_codes_without_a_meaning_are_refused() {
    let wrong = |bytes: &[u8], name: &str| match read(bytes) {
      Err(CodecError::InvalidValue { what, .. }) => assert_eq!(what, name),
      other => panic!("{other:?} for {name}"),
    };
    wrong(&[16, 0], DYE_FIELD);
    wrong(&[0, 7], COUNT_FIELD);
    wrong(&[0, 1, 42, 0], PATTERN_FIELD);
    wrong(&[0, 1, 41, 16], DYE_FIELD);
    assert!(read(&[0, 1, 41]).is_err(), "cut off");
  }
}
