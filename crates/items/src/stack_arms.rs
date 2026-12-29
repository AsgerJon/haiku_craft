//! The arms on a stack: the layers of a banner, and the field and the layers
//! of a shield, with the slot record that carries them (6.10.1, L2542,
//! L2740; R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BannerArms, BlockKind, Content, DecodeContext, DyeColor, ItemKind,
};
use haiku_core::{BinReader, BinWriter, Codec, CodecError};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Slot tag of a stack with arms (R652). APPROX: our own tag, after the look
/// tag. It is a wrapper, built as the look tag is: the tag, then the arms
/// (`BannerArms`), then the ordinary slot record of the same stack without
/// them. A banner without a layer and a
/// shield without arms write no such tag, so they are saved byte for byte as
/// they were before R652.
pub(crate) const SLOT_TAG_ARMS: u8 = 9;

/// The value an empty slot is reported with: its slot tag (R247).
const EMPTY_SLOT: u64 = 0;

/// Field name for an arms record that holds no stack, or one that is wrapped
/// again.
const ARMS_FIELD: &str = "arms slot content";

/// Field name for arms on an item that bears none, or on a banner of another
/// colour or without a layer.
const ARMS_ITEM_FIELD: &str = "arms on an item that cannot bear them";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemStack {
  /// The colour of the cloth of a banner item, or None for any other item.
  pub fn banner_field(&self, c: &Content) -> Option<DyeColor> {
    field_of(self.def(c).kind)
  }

  /// What the stack shows: for a banner its field with the layers on it, for
  /// a shield the arms on its plate, and None for a shield without arms and
  /// for every other item (R652).
  pub fn shown_arms(&self, c: &Content) -> Option<BannerArms> {
    self
      .arms
      .or_else(|| self.banner_field(c).map(BannerArms::plain))
  }

  /// The same stack showing `arms`. A banner takes the layers of arms of its
  /// own colour, and none at all when there are none. A shield takes the
  /// field with them.
  ///
  /// # Panics
  ///
  /// When the item is no shield and no banner of the colour of the field.
  pub fn with_arms(mut self, arms: BannerArms, c: &Content) -> ItemStack {
    let def = self.def(c);
    self.arms = match field_of(def.kind) {
      Some(field) if field == arms.field => {
        (!arms.is_plain()).then_some(arms)
      }
      _ => {
        assert!(bears(def.kind, &arms), "{} bears no such arms", def.name);
        Some(arms)
      }
    };
    self
  }

  /// Writes the arms record of `stack`: the arms tag, the arms, then the
  /// ordinary record of the same stack without them. `encode_slot` calls it
  /// for a stack with arms.
  ///
  /// # Panics
  ///
  /// When the stack has no arms, or its item cannot bear them; and as
  /// `encode_slot`.
  pub(crate) fn encode_arms(
    stack: &ItemStack,
    w: &mut BinWriter,
    c: &Content,
  ) {
    let def = stack.def(c);
    let Some(arms) = stack.arms else {
      panic!("{} has no arms to write", def.name);
    };
    assert!(bears(def.kind, &arms), "{} bears no such arms", def.name);
    w.u8(SLOT_TAG_ARMS);
    arms.encode(w);
    let inner = ItemStack {
      arms: None,
      ..stack.clone()
    };
    ItemStack::encode_slot(&Some(inner), w, c);
  }

  /// Reads what follows an arms tag: the arms, then one ordinary slot
  /// record, which takes them. A record whose item the catalog lacks comes
  /// back empty and is noted in `ctx.unknown_items`, as any slot's is.
  ///
  /// # Errors
  ///
  /// Any reader error, and any error of the record inside; `InvalidValue`
  /// for a record inside that is an empty slot, one of a kit from before
  /// R666 or an arms slot again, and for an item that cannot bear the arms.
  pub(crate) fn decode_arms(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Option<ItemStack>, CodecError> {
    let arms = BannerArms::decode(r)?;
    let unknown_before = ctx.unknown_items.len();
    let inner = ItemStack::decode_wrapped(r, ctx, ARMS_FIELD)?;
    let Some(mut inner) = inner else {
      if ctx.unknown_items.len() > unknown_before {
        return Ok(None);
      }
      return Err(CodecError::InvalidValue {
        what: ARMS_FIELD,
        value: EMPTY_SLOT,
      });
    };
    if inner.arms.is_some() {
      return Err(CodecError::InvalidValue {
        what: ARMS_FIELD,
        value: u64::from(SLOT_TAG_ARMS),
      });
    }
    if !bears(ctx.content.items.def(inner.item).kind, &arms) {
      return Err(CodecError::InvalidValue {
        what: ARMS_ITEM_FIELD,
        value: u64::from(SLOT_TAG_ARMS),
      });
    }
    inner.arms = Some(arms);
    Ok(Some(inner))
  }
}

/// The colour of the cloth of a banner item of `kind`, or None for any other
/// item.
fn field_of(kind: ItemKind) -> Option<DyeColor> {
  match kind {
    ItemKind::Block(BlockKind::Banner(field)) => Some(field),
    _ => None,
  }
}

/// Whether a stack of `kind` may carry `arms`: a shield any, a banner those
/// of its own colour that have a layer. A bare banner carries none.
fn bears(kind: ItemKind, arms: &BannerArms) -> bool {
  match field_of(kind) {
    Some(field) => field == arms.field && !arms.is_plain(),
    None => kind == ItemKind::Shield,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BannerLayer, BannerPattern, Enchantment};

  /// The slot tag of an ordinary stack (R247).
  const TAG_PLAIN: u8 = 1;

  /// The slot tag of the gear of a kit from before R666 (R535).
  const TAG_ISSUED: u8 = 6;

  /// The shared catalog.
  fn content() -> &'static Content {
    Content::get()
  }

  /// `count` banners of `dye`.
  fn banner(dye: DyeColor, count: u8) -> ItemStack {
    ItemStack::of(ItemKind::Block(BlockKind::Banner(dye)), count, content())
  }

  /// A red field with a white chevron.
  fn chevron() -> BannerArms {
    BannerArms::plain(DyeColor::Red).with_layer(BannerLayer {
      pattern: BannerPattern::Chevron,
      dye: DyeColor::White,
    })
  }

  /// The bytes `encode_slot` writes for `stack`.
  fn bytes_of(stack: &ItemStack) -> Vec<u8> {
    let mut w = BinWriter::new();
    ItemStack::encode_slot(&Some(stack.clone()), &mut w, content());
    w.into_bytes()
  }

  /// What `decode_slot` reads from `bytes`.
  fn decode(bytes: &[u8]) -> Result<Option<ItemStack>, CodecError> {
    let mut r = BinReader::new(bytes);
    let mut ctx = DecodeContext::new(content());
    let out = ItemStack::decode_slot(&mut r, &mut ctx);
    if out.is_ok() {
      r.finish().expect("the whole record is read");
    }
    out
  }

  /// The plain record of `count` of the item `name`, as every save since
  /// R401 has it.
  fn old_record(name: &str, count: u8) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.u8(TAG_PLAIN);
    w.str(name);
    w.u8(count);
    w.u16(0);
    w.u8(0);
    w.bool(false);
    w.u32(0);
    w.into_bytes()
  }

  #[test]
  fn r652_a_plain_banner_and_a_plain_shield_are_saved_as_before() {
    let shield = ItemStack::of(ItemKind::Shield, 1, content());
    for (stack, name) in
      [(banner(DyeColor::Red, 7), "red_banner"), (shield, "shield")]
    {
      let old = old_record(name, stack.count);
      assert_eq!(bytes_of(&stack), old, "{name}: byte for byte");
      assert_eq!(decode(&old), Ok(Some(stack)), "{name} reads as before");
    }
  }

  #[test]
  fn r652_layers_are_written_round_the_plain_record() {
    let c = content();
    let stack = banner(DyeColor::Red, 3).with_arms(chevron(), c);
    let bytes = bytes_of(&stack);
    // The tag, red (14), one layer, the chevron (15) in white (0).
    assert_eq!(bytes[..5], [SLOT_TAG_ARMS, 14, 1, 15, 0]);
    assert_eq!(bytes[5..], old_record("red_banner", 3));
    assert_eq!(decode(&bytes), Ok(Some(stack)));
  }

  #[test]
  fn r652_a_shield_keeps_its_wear_and_its_enchantments() {
    let c = content();
    let mut shield = ItemStack::of(ItemKind::Shield, 1, c)
      .with_enchants(vec![(Enchantment::Unbreaking, 2)], c)
      .with_arms(BannerArms::plain(DyeColor::Blue), c);
    shield.damage = 40;
    shield.name = Some("Wall".to_string());
    let bytes = bytes_of(&shield);
    assert_eq!(bytes[..3], [SLOT_TAG_ARMS, 11, 0]);
    assert_eq!(decode(&bytes), Ok(Some(shield.clone())));
    // R666: a shield of an old kit, whose tag stood outside the arms.
    let mut old = vec![TAG_ISSUED];
    old.extend(bytes);
    assert_eq!(decode(&old), Ok(Some(shield.with_vanishing(c))));
  }

  #[test]
  fn r652_arms_stand_only_on_a_shield_and_on_a_banner_of_their_colour() {
    let wrapped = |name: &str, count: u8, arms: BannerArms| {
      let mut w = BinWriter::new();
      w.u8(SLOT_TAG_ARMS);
      arms.encode(&mut w);
      w.raw(&old_record(name, count));
      decode(&w.into_bytes())
    };
    assert!(wrapped("red_banner", 1, chevron()).is_ok());
    assert!(wrapped("shield", 1, chevron()).is_ok());
    let bare = BannerArms::plain(DyeColor::Red);
    assert!(wrapped("shield", 1, bare).is_ok(), "a red shield");
    let refused = Err(CodecError::InvalidValue {
      what: ARMS_ITEM_FIELD,
      value: 9,
    });
    assert_eq!(wrapped("stick", 1, chevron()), refused);
    assert_eq!(wrapped("blue_banner", 1, chevron()), refused);
    assert_eq!(wrapped("red_banner", 1, bare), refused, "no layer at all");
  }

  #[test]
  fn r652_an_arms_record_holds_one_plain_stack() {
    let refused = |bytes: &[u8]| match decode(bytes) {
      Err(CodecError::InvalidValue { what, .. }) => what == ARMS_FIELD,
      _ => false,
    };
    assert!(refused(&[SLOT_TAG_ARMS, 0, 0, 0]), "an empty slot");
    let c = content();
    let inner = bytes_of(&banner(DyeColor::Red, 1).with_arms(chevron(), c));
    let mut twice = vec![SLOT_TAG_ARMS, 14, 0];
    twice.extend(inner);
    assert!(refused(&twice), "arms in arms");
  }

  #[test]
  fn r652_banners_merge_only_with_the_same_layers() {
    let c = content();
    let plain = banner(DyeColor::Red, 1);
    let shown = plain.clone().with_arms(chevron(), c);
    assert!(!plain.stacks_with(&shown));
    assert!(shown.stacks_with(&shown.clone()));
    let mut five = banner(DyeColor::Red, 5).with_arms(chevron(), c);
    let two = five.split(2);
    assert_eq!(two.arms, Some(chevron()), "a split keeps the layers");
    // A bare field on a banner is no arms, so it merges with a plain one.
    let bare = plain.clone().with_arms(BannerArms::plain(DyeColor::Red), c);
    assert_eq!(bare, plain);
    assert_eq!(
      plain.shown_arms(c),
      Some(BannerArms::plain(DyeColor::Red)),
      "a plain banner shows its field"
    );
  }

  #[test]
  fn r652_a_shield_is_called_by_the_colour_of_its_field() {
    let c = content();
    let shield = ItemStack::of(ItemKind::Shield, 1, c);
    assert_eq!(shield.shown_name(c), "Shield");
    assert_eq!(shield.shown_arms(c), None);
    let mut red = shield.with_arms(chevron(), c);
    assert_eq!(red.shown_name(c), "Red Shield", "L2542");
    red.name = Some("Wall".to_string());
    assert_eq!(red.shown_name(c), "Wall", "the name of an anvil wins");
    let banner = banner(DyeColor::Red, 1).with_arms(chevron(), c);
    assert_eq!(banner.shown_name(c), "Red Banner");
  }
}
