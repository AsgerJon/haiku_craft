//! ItemStack: an item kind and count (Spec 6.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Content, DecodeContext, FoodKind, ItemDef, ItemId, ItemKind, StatusEffect,
};
use haiku_core::{BinReader, BinWriter, CodecError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Longest item name a slot record may hold, in bytes (crate README,
/// Disk layout; our own limit, decision R83). Architecture 4.2 names
/// items in snake_case but gives no length.
const MAX_NAME_BYTES: usize = 256;

/// Field name for a stack count outside 1 to the item's max stack
/// (crate README, Disk layout; decision R83).
const COUNT_FIELD: &str = "stack count";

/// Field name for damage the item cannot carry (crate README, Disk
/// layout; decision R83).
const DAMAGE_FIELD: &str = "stack damage";

/// Field name for an unknown or misplaced stew effect code (crate
/// README, Disk layout; decision R83).
const EFFECT_FIELD: &str = "stew effect";

/// Disk code of the Regeneration stew effect in an item slot record
/// (crate README, Disk layout; decision R83).
const EFFECT_CODE_REGENERATION: u8 = 0;

/// Disk code of the Absorption stew effect in an item slot record
/// (crate README, Disk layout; decision R83).
const EFFECT_CODE_ABSORPTION: u8 = 1;

/// Disk code of the Resistance stew effect in an item slot record
/// (crate README, Disk layout; decision R83).
const EFFECT_CODE_RESISTANCE: u8 = 2;

/// Disk code of the Fire Resistance stew effect in an item slot record
/// (crate README, Disk layout; decision R83).
const EFFECT_CODE_FIRE_RESISTANCE: u8 = 3;

/// Disk code of the Poison stew effect in an item slot record (crate
/// README, Disk layout; decision R83).
const EFFECT_CODE_POISON: u8 = 4;

/// Disk code of the Hunger stew effect in an item slot record (crate
/// README, Disk layout; decision R83).
const EFFECT_CODE_HUNGER: u8 = 5;

/// Disk code of the Nausea stew effect in an item slot record (crate
/// README, Disk layout; decision R83).
const EFFECT_CODE_NAUSEA: u8 = 6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A count of one item kind plus its per-stack properties (Spec 6.1.1).
///
/// v1 stacks carry two of the spec's components: durability damage
/// (6.1.2) and the Suspicious Stew effect (7.2.3, R23).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ItemStack {
  /// The item.
  pub item: ItemId,
  /// How many, 1 to the item's max stack (Spec 6.1.2).
  pub count: u8,
  /// Durability used, below `ItemDef::max_damage` (0 without durability).
  pub damage: u16,
  /// Effect and duration in ticks a Suspicious Stew grants (R23).
  pub stew_effect: Option<(StatusEffect, u32)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemStack {
  /// A fresh stack of `count` items: no damage, no stew effect.
  ///
  /// # Panics
  ///
  /// When `count` is 0 or above the item's max stack (Spec 6.1.2), or
  /// `item` is not registered.
  pub fn new(item: ItemId, count: u8, c: &Content) -> ItemStack {
    let def = c.items.def(item);
    assert!(
      count > 0 && count <= def.max_stack,
      "a stack of {} holds 1 to {} items, not {count}",
      def.name,
      def.max_stack
    );
    ItemStack {
      item,
      count,
      damage: 0,
      stew_effect: None,
    }
  }

  /// A fresh stack of `count` items of `kind`.
  ///
  /// # Panics
  ///
  /// As `new`, and when `kind` is not registered.
  pub fn of(kind: ItemKind, count: u8, c: &Content) -> ItemStack {
    ItemStack::new(c.items.id(kind), count, c)
  }

  /// The item's definition.
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn def<'c>(&self, c: &'c Content) -> &'c ItemDef {
    c.items.def(self.item)
  }

  /// The most items one stack of this item holds (Spec 6.1.2).
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn max_stack(&self, c: &Content) -> u8 {
    self.def(c).max_stack
  }

  /// Whether the two stacks may merge: same item and same properties.
  ///
  /// Room in the target stack is the caller's check.
  pub fn stacks_with(&self, other: &ItemStack) -> bool {
    self.item == other.item
      && self.damage == other.damage
      && self.stew_effect == other.stew_effect
  }

  /// Takes `n` items off this stack into a new stack with the same
  /// properties.
  ///
  /// # Panics
  ///
  /// When `n` is 0 or not below `count`, so neither part is empty.
  pub fn split(&mut self, n: u8) -> ItemStack {
    assert!(
      n > 0 && n < self.count,
      "cannot split {n} off a stack of {}",
      self.count
    );
    self.count -= n;
    ItemStack { count: n, ..*self }
  }

  /// Adds `amount` durability damage; true when the item breaks.
  ///
  /// An item breaks when its damage reaches its durability (Spec
  /// 6.1.2, 6.2.1); the damage then equals the durability and the
  /// caller removes the stack.
  ///
  /// # Panics
  ///
  /// When the item has no durability.
  pub fn wear(&mut self, amount: u16, c: &Content) -> bool {
    let def = self.def(c);
    assert!(def.max_damage > 0, "{} has no durability to wear", def.name);
    let total = u32::from(self.damage) + u32::from(amount);
    if total >= u32::from(def.max_damage) {
      self.damage = def.max_damage;
      return true;
    }
    self.damage = u16::try_from(total).expect("total is below max_damage");
    false
  }

  /// Writes one slot: a presence flag, then the item name, count,
  /// damage, and stew effect (architecture 4.2, section 7).
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn encode_slot(
    slot: &Option<ItemStack>,
    w: &mut BinWriter,
    c: &Content,
  ) {
    let Some(stack) = slot else {
      w.bool(false);
      return;
    };
    w.bool(true);
    w.str(stack.def(c).name);
    w.u8(stack.count);
    w.u16(stack.damage);
    match stack.stew_effect {
      None => w.bool(false),
      Some((effect, ticks)) => {
        w.bool(true);
        w.u8(effect_code(effect));
        w.u32(ticks);
      }
    }
  }

  /// Reads one slot written by `encode_slot`.
  ///
  /// An item name the catalog lacks is recorded in
  /// `ctx.unknown_items` and the slot comes back empty (Spec 11.9,
  /// R13).
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` for a count of 0 or above the
  /// max stack, damage the item cannot carry (a broken or
  /// non-durable item), or a stew effect that is unknown or on an
  /// item other than Suspicious Stew.
  pub fn decode_slot(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Option<ItemStack>, CodecError> {
    if !r.bool()? {
      return Ok(None);
    }
    let name = r.str(MAX_NAME_BYTES)?;
    let count = r.u8()?;
    let damage = r.u16()?;
    let stew_effect = if r.bool()? {
      let code = r.u8()?;
      let ticks = r.u32()?;
      let effect =
        effect_from_code(code).ok_or(CodecError::InvalidValue {
          what: EFFECT_FIELD,
          value: u64::from(code),
        })?;
      Some((effect, ticks))
    } else {
      None
    };
    let item = match ctx.content.items.by_name(name) {
      Ok(id) => id,
      Err(unknown) => {
        ctx.unknown_items.push(unknown.name);
        return Ok(None);
      }
    };
    let def = ctx.content.items.def(item);
    if count == 0 || count > def.max_stack {
      return Err(CodecError::InvalidValue {
        what: COUNT_FIELD,
        value: u64::from(count),
      });
    }
    if damage != 0 && damage >= def.max_damage {
      return Err(CodecError::InvalidValue {
        what: DAMAGE_FIELD,
        value: u64::from(damage),
      });
    }
    if let Some((effect, _)) = stew_effect {
      if def.kind != ItemKind::Food(FoodKind::SuspiciousStew) {
        return Err(CodecError::InvalidValue {
          what: EFFECT_FIELD,
          value: u64::from(effect_code(effect)),
        });
      }
    }
    Ok(Some(ItemStack {
      item,
      count,
      damage,
      stew_effect,
    }))
  }
}

/// The stable disk code of a stew effect; one arm per effect, so a
/// new `StatusEffect` member fails to compile until it has a code.
fn effect_code(effect: StatusEffect) -> u8 {
  match effect {
    StatusEffect::Regeneration => EFFECT_CODE_REGENERATION,
    StatusEffect::Absorption => EFFECT_CODE_ABSORPTION,
    StatusEffect::Resistance => EFFECT_CODE_RESISTANCE,
    StatusEffect::FireResistance => EFFECT_CODE_FIRE_RESISTANCE,
    StatusEffect::Poison => EFFECT_CODE_POISON,
    StatusEffect::Hunger => EFFECT_CODE_HUNGER,
    StatusEffect::Nausea => EFFECT_CODE_NAUSEA,
  }
}

/// The effect whose disk code is `code`, or `None`.
fn effect_from_code(code: u8) -> Option<StatusEffect> {
  StatusEffect::ALL
    .iter()
    .copied()
    .find(|&e| effect_code(e) == code)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, DyeColor, RockKind, ToolKind,
    ToolMaterial, WoodType,
  };

  fn content() -> &'static Content {
    Content::get()
  }

  fn round_trip(slot: &Option<ItemStack>) -> Option<ItemStack> {
    let c = content();
    let mut w = BinWriter::new();
    ItemStack::encode_slot(slot, &mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    let out = ItemStack::decode_slot(&mut r, &mut ctx).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert!(ctx.unknown_items.is_empty());
    out
  }

  fn max_of(kind: ItemKind) -> u8 {
    let c = content();
    c.items.def(c.items.id(kind)).max_stack
  }

  #[test]
  fn spec_6_1_2_default_max_stack_is_64() {
    assert_eq!(
      max_of(ItemKind::Block(BlockKind::Rock(RockKind::Stone))),
      64
    );
    assert_eq!(
      max_of(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
      64
    );
    assert_eq!(max_of(ItemKind::Stick), 64);
    assert_eq!(max_of(ItemKind::IronIngot), 64);
  }

  #[test]
  fn spec_6_1_2_items_with_durability_stack_to_1() {
    let c = content();
    let durable: Vec<&ItemDef> =
      c.items.all().iter().filter(|d| d.max_damage > 0).collect();
    assert!(!durable.is_empty());
    for def in durable {
      assert_eq!(def.max_stack, 1, "{} has durability", def.name);
    }
  }

  #[test]
  fn spec_6_1_2_stack_size_16_items() {
    assert_eq!(max_of(ItemKind::Bucket), 16);
    assert_eq!(max_of(ItemKind::Snowball), 16);
    assert_eq!(max_of(ItemKind::Egg), 16);
    assert_eq!(max_of(ItemKind::Food(FoodKind::HoneyBottle)), 16);
  }

  #[test]
  fn spec_6_1_2_stack_size_1_items() {
    for kind in [
      ItemKind::WaterBucket,
      ItemKind::LavaBucket,
      ItemKind::MilkBucket,
      ItemKind::PowderSnowBucket,
      ItemKind::TotemOfUndying,
      ItemKind::Food(FoodKind::MushroomStew),
      ItemKind::Food(FoodKind::RabbitStew),
      ItemKind::Food(FoodKind::BeetrootSoup),
      ItemKind::Food(FoodKind::SuspiciousStew),
      ItemKind::Block(BlockKind::Bed(DyeColor::Red)),
    ] {
      assert_eq!(max_of(kind), 1, "{kind:?}");
    }
  }

  #[test]
  fn spec_6_1_2_new_accepts_a_full_stack() {
    let s = ItemStack::of(ItemKind::Stick, 64, content());
    assert_eq!(s.count, 64);
    assert_eq!(s.damage, 0);
    assert_eq!(s.stew_effect, None);
  }

  #[test]
  #[should_panic(expected = "holds 1 to 64 items, not 65")]
  fn spec_6_1_2_new_rejects_more_than_64() {
    ItemStack::of(ItemKind::Stick, 65, content());
  }

  #[test]
  #[should_panic(expected = "holds 1 to 16 items, not 17")]
  fn spec_6_1_2_new_rejects_more_than_16_buckets() {
    ItemStack::of(ItemKind::Bucket, 17, content());
  }

  #[test]
  #[should_panic(expected = "not 0")]
  fn new_rejects_an_empty_stack() {
    ItemStack::of(ItemKind::Stick, 0, content());
  }

  #[test]
  fn def_and_max_stack_read_the_catalog() {
    let c = content();
    let s = ItemStack::of(ItemKind::Bucket, 3, c);
    assert_eq!(s.def(c).kind, ItemKind::Bucket);
    assert_eq!(s.max_stack(c), 16);
  }

  #[test]
  fn spec_6_1_1_stacks_with_needs_same_item_and_properties() {
    let c = content();
    let a = ItemStack::of(ItemKind::Stick, 3, c);
    let b = ItemStack::of(ItemKind::Stick, 60, c);
    assert!(a.stacks_with(&b));
    assert!(!a.stacks_with(&ItemStack::of(ItemKind::Flint, 3, c)));
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron);
    let fresh = ItemStack::of(pick, 1, c);
    let mut worn = fresh;
    worn.damage = 5;
    assert!(!fresh.stacks_with(&worn));
    let stew = ItemStack::of(ItemKind::Food(FoodKind::SuspiciousStew), 1, c);
    let mut poison = stew;
    poison.stew_effect = Some((StatusEffect::Poison, 220));
    assert!(!stew.stacks_with(&poison));
  }

  #[test]
  fn split_keeps_properties_and_both_parts() {
    let c = content();
    let mut s = ItemStack::of(ItemKind::Stick, 10, c);
    let taken = s.split(4);
    assert_eq!((s.count, taken.count), (6, 4));
    assert!(s.stacks_with(&taken));
  }

  #[test]
  #[should_panic(expected = "cannot split 5 off a stack of 5")]
  fn split_rejects_the_whole_stack() {
    ItemStack::of(ItemKind::Stick, 5, content()).split(5);
  }

  #[test]
  #[should_panic(expected = "cannot split 0")]
  fn split_rejects_zero() {
    ItemStack::of(ItemKind::Stick, 5, content()).split(0);
  }

  #[test]
  fn spec_6_2_1_wooden_pickaxe_breaks_on_use_59() {
    let c = content();
    let kind = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood);
    let mut s = ItemStack::of(kind, 1, c);
    for used in 1..59_u16 {
      assert!(!s.wear(1, c));
      assert_eq!(s.damage, used);
    }
    assert!(s.wear(1, c));
    assert_eq!(s.damage, 59);
  }

  #[test]
  fn spec_6_3_1_sword_mining_wear_of_2() {
    let c = content();
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Gold);
    let mut s = ItemStack::of(kind, 1, c);
    for _ in 0..15 {
      assert!(!s.wear(2, c));
    }
    assert_eq!(s.damage, 30);
    assert!(s.wear(2, c));
    assert_eq!(s.damage, 32);
  }

  #[test]
  fn spec_6_5_4_diamond_helmet_lasts_363_points() {
    let c = content();
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond);
    let mut s = ItemStack::of(kind, 1, c);
    assert!(!s.wear(362, c));
    assert!(s.wear(1, c));
  }

  #[test]
  fn wear_of_zero_changes_nothing() {
    let c = content();
    let kind = ItemKind::Shears;
    let mut s = ItemStack::of(kind, 1, c);
    assert!(!s.wear(0, c));
    assert_eq!(s.damage, 0);
  }

  #[test]
  #[should_panic(expected = "stick has no durability")]
  fn wear_rejects_items_without_durability() {
    let c = content();
    ItemStack::of(ItemKind::Stick, 1, c).wear(1, c);
  }

  #[test]
  fn slot_round_trips() {
    let c = content();
    assert_eq!(round_trip(&None), None);
    let plain = Some(ItemStack::of(ItemKind::Stick, 37, c));
    assert_eq!(round_trip(&plain), plain);
    let kind = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone);
    let mut worn = ItemStack::of(kind, 1, c);
    worn.damage = 100;
    assert_eq!(round_trip(&Some(worn)), Some(worn));
    let mut stew =
      ItemStack::of(ItemKind::Food(FoodKind::SuspiciousStew), 1, c);
    stew.stew_effect = Some((StatusEffect::FireResistance, 60));
    assert_eq!(round_trip(&Some(stew)), Some(stew));
  }

  #[test]
  fn every_stew_effect_code_round_trips() {
    for e in StatusEffect::ALL {
      assert_eq!(effect_from_code(effect_code(e)), Some(e));
    }
    assert_eq!(effect_from_code(200), None);
  }

  fn raw_slot(
    name: &str,
    count: u8,
    damage: u16,
    effect: Option<u8>,
  ) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.bool(true);
    w.str(name);
    w.u8(count);
    w.u16(damage);
    match effect {
      None => w.bool(false),
      Some(code) => {
        w.bool(true);
        w.u8(code);
        w.u32(100);
      }
    }
    w.into_bytes()
  }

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

  #[test]
  fn spec_11_9_unknown_item_is_removed_and_reported() {
    let bytes = raw_slot("netherrack_wand", 3, 0, Some(4));
    let (out, unknown) = decode(&bytes);
    assert_eq!(out, Ok(None));
    assert_eq!(unknown, vec!["netherrack_wand".to_string()]);
  }

  #[test]
  fn decode_rejects_counts_outside_the_stack_size() {
    let bad = |count: u8| decode(&raw_slot("bucket", count, 0, None)).0;
    assert_eq!(
      bad(0),
      Err(CodecError::InvalidValue {
        what: COUNT_FIELD,
        value: 0,
      })
    );
    assert_eq!(
      bad(17),
      Err(CodecError::InvalidValue {
        what: COUNT_FIELD,
        value: 17,
      })
    );
    assert!(bad(16).is_ok());
  }

  #[test]
  fn decode_rejects_damage_the_item_cannot_carry() {
    let stick = decode(&raw_slot("stick", 1, 1, None)).0;
    assert_eq!(
      stick,
      Err(CodecError::InvalidValue {
        what: DAMAGE_FIELD,
        value: 1,
      })
    );
    let broken = decode(&raw_slot("wooden_pickaxe", 1, 59, None)).0;
    assert!(broken.is_err());
    let worn = decode(&raw_slot("wooden_pickaxe", 1, 58, None)).0;
    assert_eq!(worn.expect("valid").expect("present").damage, 58);
  }

  #[test]
  fn decode_rejects_bad_or_misplaced_stew_effects() {
    let unknown = decode(&raw_slot("suspicious_stew", 1, 0, Some(99))).0;
    assert_eq!(
      unknown,
      Err(CodecError::InvalidValue {
        what: EFFECT_FIELD,
        value: 99,
      })
    );
    let misplaced = decode(&raw_slot("stick", 1, 0, Some(4))).0;
    assert!(misplaced.is_err());
  }
}
