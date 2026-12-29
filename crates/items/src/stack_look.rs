//! The look of a stack: its dye colour and its armour trim, and the slot
//! record that carries them (elytra spec, "Leather armor dyeing
//! (vanilla)", "Addition: dyeable elytra" and "Armor trims"; R565, R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  is_dyeable, ArmorTrim, Content, DecodeContext, TrimMaterial, TrimPattern,
};
use haiku_core::{BinReader, BinWriter, CodecError, Rgb};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Slot tag of a stack with a look: a dye colour, an armour trim, or both
/// (R565, R566). APPROX: our own tag, after the custom potion tag. It is
/// a wrapper: the tag, then the look, then
/// the ordinary slot record of the same stack without the look, whatever
/// form that one takes. The look is a flags byte, then the colour as a
/// `u32` of `0x00RRGGBB` when bit 0 is set, then the pattern code and the
/// material code, one `u8` each, when bit 1 is set. In a save from before
/// R666 the tag of an old kit stands outside it.
pub(crate) const SLOT_TAG_LOOK: u8 = 8;

/// The bit of the look flags that says a dye colour follows (R565).
const LOOK_FLAG_DYED: u8 = 1;

/// The bit of the look flags that says a trim follows (R566).
const LOOK_FLAG_TRIM: u8 = 2;

/// Every bit the look flags may hold.
const LOOK_FLAGS: u8 = LOOK_FLAG_DYED | LOOK_FLAG_TRIM;

/// The bits a dye colour may use, `0x00RRGGBB` (R565).
const DYE_COLOR_MASK: u32 = 0x00FF_FFFF;

/// The value an empty slot is reported with: its slot tag (R247).
const EMPTY_SLOT: u64 = 0;

/// Field name for look flags that are zero or hold an unknown bit (R565).
const LOOK_FLAGS_FIELD: &str = "look flags";

/// Field name for a dye colour with bits above the low 24 (R565).
const DYE_COLOR_FIELD: &str = "dye colour";

/// Field name for a trim pattern code no pattern has (R566).
const TRIM_PATTERN_FIELD: &str = "trim pattern";

/// Field name for a trim material code no material has (R566).
const TRIM_MATERIAL_FIELD: &str = "trim material";

/// Field name for a look record that holds no stack, one in the wrapper of
/// an old kit, or a second look (R565).
const LOOK_FIELD: &str = "look slot content";

/// Field name for a dye colour on an item that cannot be dyed (R565).
const DYE_ITEM_FIELD: &str = "dye colour on a non-dyeable item";

/// Field name for a trim on an item that takes none (R566).
const TRIM_ITEM_FIELD: &str = "trim on a non-trimmable item";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemStack {
  /// The same stack dyed `color` (R565). The colour replaces a stored
  /// one; mixing is the dye recipe's work (`CraftingGrid`).
  ///
  /// # Panics
  ///
  /// When the item cannot be dyed (`haiku_content::is_dyeable`).
  pub fn with_dyed(mut self, color: Rgb, c: &Content) -> ItemStack {
    let def = self.def(c);
    assert!(is_dyeable(def.kind), "{} cannot be dyed", def.name);
    self.dyed = Some(color);
    self
  }

  /// The same stack carrying `trim` (R566). The trim replaces a stored
  /// one.
  ///
  /// # Panics
  ///
  /// When the item takes no trim (`ArmorTrim::fits`).
  pub fn with_trim(mut self, trim: ArmorTrim, c: &Content) -> ItemStack {
    let def = self.def(c);
    assert!(
      ArmorTrim::fits(def.kind),
      "{} takes no armour trim",
      def.name
    );
    self.trim = Some(trim);
    self
  }

  /// Writes the look record of `stack`: the look tag, the look, then the
  /// ordinary record of the same stack without the look (R565, R566).
  /// `encode_slot` calls it for a stack with a colour or a trim.
  ///
  /// # Panics
  ///
  /// When the stack has neither a colour nor a trim, carries a colour
  /// but cannot be dyed, or carries a trim but takes none; and as
  /// `encode_slot`.
  pub(crate) fn encode_look(
    stack: &ItemStack,
    w: &mut BinWriter,
    c: &Content,
  ) {
    let def = stack.def(c);
    assert!(
      stack.dyed.is_none() || is_dyeable(def.kind),
      "{} carries a dye colour but cannot be dyed",
      def.name
    );
    assert!(
      stack.trim.is_none() || ArmorTrim::fits(def.kind),
      "{} carries a trim but takes none",
      def.name
    );
    let mut flags: u8 = 0;
    if stack.dyed.is_some() {
      flags |= LOOK_FLAG_DYED;
    }
    if stack.trim.is_some() {
      flags |= LOOK_FLAG_TRIM;
    }
    assert!(flags != 0, "{} has no look to write", def.name);
    w.u8(SLOT_TAG_LOOK);
    w.u8(flags);
    if let Some(color) = stack.dyed {
      w.u32(color.to_u32());
    }
    if let Some(trim) = stack.trim {
      w.u8(trim.pattern.code());
      w.u8(trim.material.code());
    }
    let inner = ItemStack {
      dyed: None,
      trim: None,
      ..stack.clone()
    };
    ItemStack::encode_slot(&Some(inner), w, c);
  }

  /// Reads what follows a look tag: the look, then one ordinary slot
  /// record, which takes the look (R565, R566). A record whose item the
  /// catalog lacks comes back empty and is noted in `ctx.unknown_items`,
  /// as any slot's is.
  ///
  /// # Errors
  ///
  /// Any reader error, and any error of the record inside; `InvalidValue`
  /// for flags that are zero or hold a bit other than 0 and 1, a colour
  /// above `0xFFFFFF`, a pattern or material code that names none, a
  /// record inside that is an empty slot, one of an old kit or a look slot
  /// again, a colour on an item that cannot be dyed, or a trim on an item
  /// that takes none.
  pub(crate) fn decode_look(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Option<ItemStack>, CodecError> {
    let flags = r.u8()?;
    if flags == 0 || flags & !LOOK_FLAGS != 0 {
      return Err(CodecError::InvalidValue {
        what: LOOK_FLAGS_FIELD,
        value: u64::from(flags),
      });
    }
    let dyed = if flags & LOOK_FLAG_DYED != 0 {
      let raw = r.u32()?;
      if raw > DYE_COLOR_MASK {
        return Err(CodecError::InvalidValue {
          what: DYE_COLOR_FIELD,
          value: u64::from(raw),
        });
      }
      Some(Rgb::from_hex(raw))
    } else {
      None
    };
    let trim = if flags & LOOK_FLAG_TRIM != 0 {
      Some(decode_trim(r)?)
    } else {
      None
    };
    let unknown_before = ctx.unknown_items.len();
    let inner = ItemStack::decode_wrapped(r, ctx, LOOK_FIELD)?;
    let Some(mut inner) = inner else {
      if ctx.unknown_items.len() > unknown_before {
        return Ok(None);
      }
      return Err(CodecError::InvalidValue {
        what: LOOK_FIELD,
        value: EMPTY_SLOT,
      });
    };
    if inner.dyed.is_some() || inner.trim.is_some() {
      return Err(CodecError::InvalidValue {
        what: LOOK_FIELD,
        value: u64::from(SLOT_TAG_LOOK),
      });
    }
    let kind = ctx.content.items.def(inner.item).kind;
    if dyed.is_some() && !is_dyeable(kind) {
      return Err(CodecError::InvalidValue {
        what: DYE_ITEM_FIELD,
        value: u64::from(flags),
      });
    }
    if trim.is_some() && !ArmorTrim::fits(kind) {
      return Err(CodecError::InvalidValue {
        what: TRIM_ITEM_FIELD,
        value: u64::from(flags),
      });
    }
    inner.dyed = dyed;
    inner.trim = trim;
    Ok(Some(inner))
  }
}

/// Reads the trim of a look record: the pattern code, then the material
/// code (R566).
///
/// # Errors
///
/// Any reader error; `InvalidValue` for a code that names no pattern or
/// no material.
fn decode_trim(r: &mut BinReader<'_>) -> Result<ArmorTrim, CodecError> {
  let pattern_code = r.u8()?;
  let material_code = r.u8()?;
  let pattern = TrimPattern::from_code(pattern_code).ok_or(
    CodecError::InvalidValue {
      what: TRIM_PATTERN_FIELD,
      value: u64::from(pattern_code),
    },
  )?;
  let material = TrimMaterial::from_code(material_code).ok_or(
    CodecError::InvalidValue {
      what: TRIM_MATERIAL_FIELD,
      value: u64::from(material_code),
    },
  )?;
  Ok(ArmorTrim { pattern, material })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, Enchantment, ItemKind,
  };

  /// The slot tag of an ordinary stack (R247).
  const TAG_PLAIN: u8 = 1;

  /// The slot tag of a stack with enchantments (R331).
  const TAG_ENCHANTED: u8 = 3;

  /// The slot tag of the gear of a kit from before R666 (R535).
  const TAG_ISSUED: u8 = 6;

  /// The shared catalog.
  fn content() -> &'static Content {
    Content::get()
  }

  /// One fresh leather piece.
  fn leather(piece: ArmorPiece) -> ItemStack {
    let kind = ItemKind::Armor(piece, ArmorMaterial::Leather);
    ItemStack::of(kind, 1, content())
  }

  /// The trim of the Coast pattern in Gold: codes 1 and 4.
  fn coast_gold() -> ArmorTrim {
    ArmorTrim {
      pattern: TrimPattern::Coast,
      material: TrimMaterial::Gold,
    }
  }

  /// The bytes `encode_slot` writes for `stack`.
  fn bytes_of(stack: &ItemStack) -> Vec<u8> {
    let mut w = BinWriter::new();
    ItemStack::encode_slot(&Some(stack.clone()), &mut w, content());
    w.into_bytes()
  }

  /// What `decode_slot` reads from `bytes`, and the unknown item names.
  fn decode(
    bytes: &[u8],
  ) -> (Result<Option<ItemStack>, CodecError>, Vec<String>) {
    let mut r = BinReader::new(bytes);
    let mut ctx = DecodeContext::new(content());
    let out = ItemStack::decode_slot(&mut r, &mut ctx);
    if out.is_ok() {
      r.finish().expect("the whole record is read");
    }
    (out, ctx.unknown_items)
  }

  /// `stack` written and read back.
  fn round_trip(stack: &ItemStack) -> ItemStack {
    let (out, unknown) = decode(&bytes_of(stack));
    assert!(unknown.is_empty());
    out.expect("decodes").expect("a stack")
  }

  /// Appends the plain record of one fresh item named `name`, as every
  /// save since R401 writes it.
  fn plain_record(w: &mut BinWriter, name: &str) {
    w.u8(TAG_PLAIN);
    w.str(name);
    w.u8(1);
    w.u16(0);
    w.bool(false);
    w.bool(false);
    w.u32(0);
  }

  /// A look record with `flags` and the raw `look` bytes, around the
  /// plain record of `name`.
  fn look_record(flags: u8, look: &[u8], name: &str) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.u8(SLOT_TAG_LOOK);
    w.u8(flags);
    w.raw(look);
    plain_record(&mut w, name);
    w.into_bytes()
  }

  /// The error `decode_slot` gives for `bytes`.
  fn error_of(bytes: &[u8]) -> CodecError {
    decode(bytes).0.expect_err("the record is refused")
  }

  #[test]
  fn r565_a_fresh_stack_has_no_colour_and_no_trim() {
    let helmet = leather(ArmorPiece::Helmet);
    assert_eq!(helmet.dyed, None);
    assert_eq!(helmet.trim, None);
    let wings = ItemStack::of(ItemKind::Elytra, 1, content());
    assert_eq!((wings.dyed, wings.trim), (None, None));
  }

  #[test]
  fn r565_with_dyed_sets_and_replaces_the_colour() {
    let c = content();
    let red = Rgb::from_hex(0xB02E26);
    let blue = Rgb::from_hex(0x3C44AA);
    let helmet = leather(ArmorPiece::Helmet).with_dyed(red, c);
    assert_eq!(helmet.dyed, Some(red));
    assert_eq!(helmet.with_dyed(blue, c).dyed, Some(blue));
    let wings = ItemStack::of(ItemKind::Elytra, 1, c).with_dyed(red, c);
    assert_eq!(wings.dyed, Some(red), "the Elytra is dyeable");
  }

  #[test]
  #[should_panic(expected = "cannot be dyed")]
  fn r565_an_iron_helmet_takes_no_colour() {
    let c = content();
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    ItemStack::of(kind, 1, c).with_dyed(Rgb::from_hex(0x123456), c);
  }

  #[test]
  #[should_panic(expected = "takes no armour trim")]
  fn r566_a_stick_takes_no_trim() {
    let c = content();
    ItemStack::of(ItemKind::Stick, 1, c).with_trim(coast_gold(), c);
  }

  #[test]
  fn r565_a_dyed_trimmed_enchanted_stack_round_trips_as_tag_8() {
    let c = content();
    let mut coat = leather(ArmorPiece::Chestplate)
      .with_enchants(vec![(Enchantment::Protection, 2)], c)
      .with_dyed(Rgb::from_hex(0xAD5398), c)
      .with_trim(coast_gold(), c);
    coat.damage = 10;
    coat.name = Some("Coat".to_string());
    coat.prior_work = 3;
    let bytes = bytes_of(&coat);
    // The tag, the flags (colour and trim), the colour as a u32, the
    // pattern code, the material code, then the enchanted record.
    assert_eq!(
      bytes[..9],
      [SLOT_TAG_LOOK, 3, 0x00, 0xAD, 0x53, 0x98, 1, 4, TAG_ENCHANTED]
    );
    let back = round_trip(&coat);
    assert_eq!(back, coat);
    assert_eq!(back.dyed, Some(Rgb::from_hex(0xAD5398)));
    assert_eq!(back.trim, Some(coast_gold()));
    assert_eq!(back.level_of(Enchantment::Protection), 2);
    assert_eq!((back.damage, back.prior_work), (10, 3));
    assert_eq!(back.name.as_deref(), Some("Coat"));
  }

  #[test]
  fn r565_a_colour_alone_and_a_trim_alone_round_trip() {
    let c = content();
    let wings = ItemStack::of(ItemKind::Elytra, 1, c)
      .with_dyed(Rgb::from_hex(0x00FF7F), c);
    let bytes = bytes_of(&wings);
    assert_eq!(
      bytes[..7],
      [SLOT_TAG_LOOK, 1, 0x00, 0x00, 0xFF, 0x7F, TAG_PLAIN],
      "flags 1: only the colour follows"
    );
    assert_eq!(round_trip(&wings), wings);
    let diamond = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond);
    let trim = ArmorTrim {
      pattern: TrimPattern::Wild,
      material: TrimMaterial::Resin,
    };
    let boots = ItemStack::of(diamond, 1, c).with_trim(trim, c);
    let bytes = bytes_of(&boots);
    assert_eq!(
      bytes[..5],
      [SLOT_TAG_LOOK, 2, 17, 10, TAG_PLAIN],
      "flags 2: only the pattern and the material follow"
    );
    assert_eq!(round_trip(&boots), boots);
  }

  #[test]
  fn r666_a_worn_piece_of_an_old_kit_keeps_its_look_and_takes_the_curse() {
    let c = content();
    let boots = leather(ArmorPiece::Boots)
      .with_enchants(vec![(Enchantment::FeatherFalling, 1)], c)
      .with_dyed(Rgb::from_hex(0x3C44AA), c)
      .with_trim(coast_gold(), c);
    let mut old = vec![TAG_ISSUED];
    old.extend(bytes_of(&boots));
    assert_eq!(old[..2], [TAG_ISSUED, SLOT_TAG_LOOK], "as it was saved");
    let back = decode(&old).0.expect("decodes").expect("a stack");
    assert_eq!(back, boots.with_vanishing(c));
    assert_eq!(bytes_of(&back)[0], SLOT_TAG_LOOK, "and it is saved so");
    assert_eq!(round_trip(&back), back);
  }

  #[test]
  fn r565_a_stack_without_a_look_writes_no_wrapper() {
    let c = content();
    let plain = leather(ArmorPiece::Helmet);
    assert_eq!(bytes_of(&plain)[0], TAG_PLAIN, "the record of R247");
    let enchanted = leather(ArmorPiece::Helmet)
      .with_enchants(vec![(Enchantment::Protection, 1)], c);
    assert_eq!(bytes_of(&enchanted)[0], TAG_ENCHANTED, "as R331 wrote it");
  }

  #[test]
  fn r565_old_records_decode_with_no_colour_and_no_trim() {
    let mut w = BinWriter::new();
    plain_record(&mut w, "leather_helmet");
    let old = decode(&w.into_bytes()).0.expect("decodes").expect("a stack");
    assert_eq!((old.dyed, old.trim), (None, None));
    let mut w = BinWriter::new();
    w.u8(TAG_ISSUED);
    plain_record(&mut w, "elytra");
    let old = decode(&w.into_bytes()).0.expect("decodes").expect("a stack");
    assert!(old.vanishes_on_death(), "the curse for the mark (R666)");
    assert_eq!((old.dyed, old.trim), (None, None));
  }

  #[test]
  fn r565_zero_flags_and_unknown_flag_bits_are_refused() {
    let colour = [0x00, 0x12, 0x34, 0x56];
    for flags in [0u8, 4, 5, 8, 0x80, 0xFF] {
      assert_eq!(
        error_of(&look_record(flags, &colour, "leather_helmet")),
        CodecError::InvalidValue {
          what: LOOK_FLAGS_FIELD,
          value: u64::from(flags),
        },
        "flags {flags}"
      );
    }
  }

  #[test]
  fn r565_a_colour_above_24_bits_is_refused() {
    let bad = look_record(1, &[0x01, 0x00, 0x00, 0x00], "leather_helmet");
    assert_eq!(
      error_of(&bad),
      CodecError::InvalidValue {
        what: DYE_COLOR_FIELD,
        value: 0x0100_0000,
      }
    );
    let top = look_record(1, &[0x00, 0xFF, 0xFF, 0xFF], "leather_helmet");
    let white = decode(&top).0.expect("decodes").expect("a stack");
    assert_eq!(white.dyed, Some(Rgb::from_hex(0xFFFFFF)));
  }

  #[test]
  fn r566_unknown_pattern_and_material_codes_are_refused() {
    assert_eq!(
      error_of(&look_record(2, &[18, 0], "leather_helmet")),
      CodecError::InvalidValue {
        what: TRIM_PATTERN_FIELD,
        value: 18,
      }
    );
    assert_eq!(
      error_of(&look_record(2, &[0, 11], "leather_helmet")),
      CodecError::InvalidValue {
        what: TRIM_MATERIAL_FIELD,
        value: 11,
      }
    );
    let last = look_record(2, &[17, 10], "leather_helmet");
    let stack = decode(&last).0.expect("decodes").expect("a stack");
    assert_eq!(
      stack.trim,
      Some(ArmorTrim {
        pattern: TrimPattern::Wild,
        material: TrimMaterial::Resin,
      })
    );
  }

  #[test]
  fn r565_a_look_on_an_item_that_takes_none_is_refused() {
    let colour = [0x00, 0x12, 0x34, 0x56];
    assert_eq!(
      error_of(&look_record(1, &colour, "iron_helmet")),
      CodecError::InvalidValue {
        what: DYE_ITEM_FIELD,
        value: 1,
      },
      "iron takes a trim but no colour"
    );
    assert_eq!(
      error_of(&look_record(2, &[0, 0], "stick")),
      CodecError::InvalidValue {
        what: TRIM_ITEM_FIELD,
        value: 2,
      }
    );
    let trimmed = look_record(2, &[0, 0], "iron_helmet");
    assert!(decode(&trimmed).0.is_ok(), "an iron helmet takes a trim");
  }

  #[test]
  fn r565_a_look_around_nothing_a_mark_or_a_second_look_is_refused() {
    let colour = [0x00, 0x12, 0x34, 0x56];
    let mut empty = BinWriter::new();
    empty.u8(SLOT_TAG_LOOK);
    empty.u8(1);
    empty.raw(&colour);
    empty.u8(0);
    assert_eq!(
      error_of(&empty.into_bytes()),
      CodecError::InvalidValue {
        what: LOOK_FIELD,
        value: 0,
      }
    );
    let refused = CodecError::InvalidValue {
      what: LOOK_FIELD,
      value: u64::from(SLOT_TAG_LOOK),
    };
    let mut marked = BinWriter::new();
    marked.u8(SLOT_TAG_LOOK);
    marked.u8(1);
    marked.raw(&colour);
    marked.u8(TAG_ISSUED);
    plain_record(&mut marked, "leather_helmet");
    let inside = CodecError::InvalidValue {
      what: LOOK_FIELD,
      value: u64::from(TAG_ISSUED),
    };
    assert_eq!(error_of(&marked.into_bytes()), inside, "the mark inside");
    let mut twice = BinWriter::new();
    twice.u8(SLOT_TAG_LOOK);
    twice.u8(1);
    twice.raw(&colour);
    twice.raw(&look_record(2, &[0, 0], "leather_helmet"));
    assert_eq!(error_of(&twice.into_bytes()), refused, "a second look");
  }

  #[test]
  fn r565_a_look_record_of_an_unknown_item_is_reported_and_empty() {
    let bytes = look_record(3, &[0, 0, 0, 9, 2, 5], "netherrack_wand");
    let (out, unknown) = decode(&bytes);
    assert_eq!(out, Ok(None));
    assert_eq!(unknown, vec!["netherrack_wand".to_string()]);
  }

  #[test]
  fn r565_a_colour_and_a_trim_keep_stacks_apart_and_survive_a_clone() {
    let c = content();
    let plain = leather(ArmorPiece::Leggings);
    let dyed = plain.clone().with_dyed(Rgb::from_hex(0x5E7C16), c);
    let trimmed = plain.clone().with_trim(coast_gold(), c);
    assert!(!plain.stacks_with(&dyed), "a colour keeps stacks apart");
    assert!(!plain.stacks_with(&trimmed), "a trim keeps stacks apart");
    assert!(!dyed.stacks_with(&trimmed));
    assert!(dyed.stacks_with(&dyed.clone()));
    assert!(trimmed.stacks_with(&trimmed.clone()));
    let other = plain.with_dyed(Rgb::from_hex(0x5E7C17), c);
    assert!(!dyed.stacks_with(&other), "another colour is another stack");
  }

  #[test]
  fn r565_a_dyed_piece_inside_a_shulker_box_round_trips() {
    let c = content();
    let mut slots: Vec<Option<ItemStack>> = vec![None; 27];
    slots[4] = Some(
      leather(ArmorPiece::Helmet)
        .with_dyed(Rgb::from_hex(0xF9801D), c)
        .with_trim(coast_gold(), c),
    );
    let shulker = ItemStack::of(ItemKind::Block(BlockKind::ShulkerBox), 1, c)
      .with_contents(slots, c);
    assert_eq!(round_trip(&shulker), shulker);
  }
}
