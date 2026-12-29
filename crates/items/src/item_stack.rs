//! ItemStack: an item kind and count (Spec 6.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  enchantability, BlockKind, Content, CustomPotion, DecodeContext,
  Enchantment, FoodKind, ItemDef, ItemId, ItemKind, PotionBase,
  PotionEffect, PotionForm, PotionTier, PotionType, StatusEffect,
};
use haiku_core::{BinReader, BinWriter, Codec, CodecError, Rgb, Rng};

use crate::CompassTarget;
use crate::stack_arms::SLOT_TAG_ARMS;
use crate::stack_look::SLOT_TAG_LOOK;
use haiku_content::{ArmorTrim, BannerArms};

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

/// Disk code of the Speed stew effect in an item slot record. Appended
/// after the v1 codes, which never move (decision R83).
const EFFECT_CODE_SPEED: u8 = 7;

/// Disk code of the Slowness stew effect in an item slot record
/// (decision R83).
const EFFECT_CODE_SLOWNESS: u8 = 8;

/// Disk code of the Strength stew effect in an item slot record
/// (decision R83).
const EFFECT_CODE_STRENGTH: u8 = 9;

/// Disk code of the Weakness stew effect in an item slot record
/// (decision R83).
const EFFECT_CODE_WEAKNESS: u8 = 10;

/// Disk code of the Jump Boost stew effect in an item slot record
/// (decision R83).
const EFFECT_CODE_JUMP_BOOST: u8 = 11;

/// Disk code of the Night Vision stew effect in an item slot record
/// (decision R83).
const EFFECT_CODE_NIGHT_VISION: u8 = 12;

/// Disk code of the Invisibility stew effect in an item slot record
/// (decision R83).
const EFFECT_CODE_INVISIBILITY: u8 = 13;

/// Disk code of the Instant Health stew effect in an item slot record
/// (decision R83).
const EFFECT_CODE_INSTANT_HEALTH: u8 = 14;

/// Disk code of the Instant Damage stew effect in an item slot record
/// (decision R83).
const EFFECT_CODE_INSTANT_DAMAGE: u8 = 15;

/// Disk code of the Water Breathing effect (R547). The codes from 16 on
/// follow the order of `StatusEffect::ALL` and are never reused.
const EFFECT_CODE_WATER_BREATHING: u8 = 16;

/// Disk code of the Slow Falling effect (R547).
const EFFECT_CODE_SLOW_FALLING: u8 = 17;

/// Disk code of the Luck effect (R547).
const EFFECT_CODE_LUCK: u8 = 18;

/// Disk code of the Wind Charged effect (R547).
const EFFECT_CODE_WIND_CHARGED: u8 = 19;

/// Disk code of the Weaving effect (R547).
const EFFECT_CODE_WEAVING: u8 = 20;

/// Disk code of the Oozing effect (R547).
const EFFECT_CODE_OOZING: u8 = 21;

/// Disk code of the Infested effect (R547).
const EFFECT_CODE_INFESTED: u8 = 22;

/// Disk code of the Hero of the Village effect (R575). No item has it.
const EFFECT_CODE_HERO_OF_THE_VILLAGE: u8 = 23;

/// Disk code of the Saturation effect (R596).
const EFFECT_CODE_SATURATION: u8 = 24;

/// Disk code of the Blindness effect (R596).
const EFFECT_CODE_BLINDNESS: u8 = 25;

/// Disk code of the Wither effect (R596).
const EFFECT_CODE_WITHER: u8 = 26;

/// Disk code of the Haste effect (R678). No item has it.
const EFFECT_CODE_HASTE: u8 = 27;

/// The durability that a point of experience gives back to an item with
/// Mending (the owner's second playtest report of 28 December 2026, 1;
/// L4878; R676).
const MEND_PER_POINT: u32 = 2;

/// Form of the stew field with no effect: the byte of `false`, which the
/// field had while it was a flag (R596).
const STEW_NONE: u8 = 0;

/// Form of the stew field with one effect, its code and its ticks: the
/// byte of `true` of the older flag, so older slots read as they did.
const STEW_ONE: u8 = 1;

/// Form of the stew field with two effects or more: a `u8` count, then
/// the code and the ticks of each (R596).
const STEW_LIST: u8 = 2;

/// Field name for a form of the stew field above 2, or a list that holds
/// fewer than two effects (R596).
const STEW_FORM_FIELD: &str = "stew effect list";

/// Number of slots a shulker box carries on its item (Spec 4.4.12,
/// L1741; R247).
const SHULKER_SLOTS: usize = 27;

/// Slot tag of an empty slot in an item slot record (R247).
const SLOT_TAG_EMPTY: u8 = 0;

/// Slot tag of a stack that carries no shulker contents (R247).
const SLOT_TAG_PLAIN: u8 = 1;

/// Slot tag of a stack that carries shulker contents (R247).
const SLOT_TAG_CONTENTS: u8 = 2;

/// Field name for a slot tag outside 0 to 3 (R247, R331).
const SLOT_TAG_FIELD: &str = "slot tag";

/// Slot tag of a stack that carries enchantments (R331).
const SLOT_TAG_ENCHANTED: u8 = 3;

/// Slot tag of a potion stack, which carries its potion type after the
/// other fields (R402). APPROX: our own tag, after the enchanted tag.
const SLOT_TAG_POTION: u8 = 4;

/// Slot tag of a bound Ender Compass (R533). APPROX: our own tag, after
/// the potion tag. It carries the compass target after the other fields.
/// No enchantment applies to the compass (the curse of vanishing's
/// compass target matches no item yet), so none is written.
const SLOT_TAG_COMPASS: u8 = 5;

/// Slot tag that the gear of a kit was written with before R666 (R535).
/// Such a stack bore a mark of its own, "Issued", which is gone. The tag is
/// a wrapper: the ordinary slot record of the same stack follows it,
/// whatever form that one takes. It is still read (`decode_issued`) and
/// never written, and it may be given to nothing else.
const SLOT_TAG_ISSUED: u8 = 6;

/// Slot tag of a potion stack with custom data (potion spec, Overview;
/// R547). APPROX: our own tag, after the issued tag. It is written like
/// the potion tag, and after the potion type it carries the custom colour
/// and the custom effects.
const SLOT_TAG_CUSTOM_POTION: u8 = 7;

/// Field name for custom potion data that holds nothing, or sits on an
/// item that is not a potion (R547).
const CUSTOM_POTION_FIELD: &str = "custom potion data";

/// Field name for a record of an old kit that holds no stack, or that is
/// wrapped in a second one (R535, R666).
const ISSUED_FIELD: &str = "issued slot content";

/// Field name for a compass target on an item that is not an Ender
/// Compass (R533).
const COMPASS_ITEM_FIELD: &str = "compass target on a non-compass item";

/// Field name for a potion type code no potion type has (R402).
const POTION_CODE_FIELD: &str = "potion type";

/// Field name for a potion type on an item that is not a potion (R402).
const POTION_ITEM_FIELD: &str = "potion type on a non-potion item";

/// Field name for an enchantment code no enchantment has (R331).
const ENCHANT_CODE_FIELD: &str = "enchantment code";

/// Field name for an enchantment level outside 1 to its maximum (R331).
const ENCHANT_LEVEL_FIELD: &str = "enchantment level";

/// Field name for an enchantment the item cannot take (R331).
const ENCHANT_TARGET_FIELD: &str = "enchantment target";

/// Field name for an enchantment repeated on one stack, or one that
/// conflicts with another on it (R331).
const ENCHANT_CONFLICT_FIELD: &str = "enchantment conflict";

/// Field name for an enchanted slot that lists no enchantment (R331).
const ENCHANT_COUNT_FIELD: &str = "enchantment count";

/// Field name for shulker contents that do not hold 27 slots (R247).
const CONTENTS_FIELD: &str = "shulker contents";

/// Field name for shulker contents on an item that is not a shulker
/// box (R247).
const CONTENTS_ITEM_FIELD: &str = "shulker contents on a non-shulker item";

/// Longest custom item name, in characters (Spec 7.7.1, L2994, L5526).
pub(crate) const ITEM_NAME_CHARS: usize = 50;

/// Field name for a custom name that is blank or longer than
/// `ITEM_NAME_CHARS` (R401).
const NAME_FIELD: &str = "item name";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A count of one item kind plus its per-stack properties (Spec 6.1.1).
///
/// v1 stacks carry four of the spec's components: durability damage
/// (6.1.2), the Suspicious Stew effect (7.2.3, R23), shulker box
/// contents (4.4.12, R247), and enchantments (7.7, 10.8, R331).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ItemStack {
  /// The item.
  pub item: ItemId,
  /// How many, 1 to the item's max stack (Spec 6.1.2).
  pub count: u8,
  /// Durability used, below `ItemDef::max_damage` (0 without durability).
  pub damage: u16,
  /// The effects a Suspicious Stew gives when it is eaten, each with its
  /// duration in ticks, all at level I (suspicious stew document, 4;
  /// R596). Every normal way of getting a stew stores exactly one. A stew
  /// with none, as a command makes it, is only food. Empty for every other
  /// item. Nothing may show it to a player in survival.
  pub stew_effects: Vec<(StatusEffect, u32)>,
  /// The slots a shulker box carries on its item (Spec 4.4.12, R247).
  ///
  /// `None` for every other item and for an empty shulker box. When
  /// `Some`, the vector holds exactly 27 slots and at least one stack.
  pub contents: Option<Vec<Option<ItemStack>>>,
  /// The enchantments on the stack with their levels (Spec 7.7, 10.8;
  /// R331).
  ///
  /// Empty when there are none. Each enchantment appears once, applies
  /// to the item, is at a level from 1 to its maximum, and conflicts
  /// with no other on the stack. `with_enchants` and `decode_slot`
  /// check this, and `encode_slot` checks it before writing.
  pub enchants: Vec<(Enchantment, u8)>,
  /// The custom name given on an anvil (Spec 7.7.1; R401), at most
  /// `ITEM_NAME_CHARS` characters and never blank. `None` when unnamed.
  pub name: Option<String>,
  /// The prior-work penalty of the stack (Spec 7.7.2; R401). Zero for a
  /// fresh item. Each anvil operation sets it to twice the larger input
  /// value plus one, except a pure rename, which leaves it unchanged.
  /// APPROX: the spec sets no cap, so it saturates at `u32::MAX`.
  pub prior_work: u32,
  /// The potion type of a Potion, Splash Potion, or Lingering Potion
  /// (Spec 10.11; R402). `None` for every other item. A potion item
  /// carries one, and `with_potion` and `decode_slot` check it.
  pub potion: Option<PotionType>,
  /// The Gatehouse door a bound Ender Compass points to (design 6.4;
  /// R533). `None` for every other item and for an unbound compass, such
  /// as one given by command, whose needle spins. `with_compass` and
  /// `decode_slot` check the item.
  pub compass: Option<CompassTarget>,
  /// The extra effects and custom colour of a potion (potion spec,
  /// Overview; R547). `None` for every other item and for a potion that
  /// has none. The custom name is `name`. `with_custom_potion` and
  /// `decode_slot` check the item.
  pub custom_potion: Option<CustomPotion>,
  /// The dye colour of a dyed item (elytra spec, "Leather armor dyeing
  /// (vanilla)" and "Addition: dyeable elytra"; R565). `None` for an
  /// undyed item and for every item that cannot be dyed. `with_dyed` and
  /// `decode_slot` check the item (stack_look.rs).
  pub dyed: Option<Rgb>,
  /// The armour trim of the item (elytra spec, "Armor trims"; R566).
  /// `None` for an item without one and for every item that takes none.
  /// `with_trim` and `decode_slot` check the item (stack_look.rs).
  pub trim: Option<ArmorTrim>,
  /// The arms of a banner with layers, or of a shield (6.10.1, L2542;
  /// R652). `None` for a banner without a layer, whose field its item
  /// tells, for a shield without arms, and for every other item.
  /// `with_arms` and `decode_slot` check the item (stack_arms.rs).
  pub arms: Option<BannerArms>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemStack {
  /// A fresh stack of `count` items: no damage, no stew effect, no
  /// shulker contents, no enchantments, no name, no prior work. A potion
  /// item starts as a Water potion, the base of every chain (Spec 10.10;
  /// R402), so a potion always carries a type.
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
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let potion = PotionForm::of_item(def.kind).map(|_| water);
    ItemStack {
      item,
      count,
      damage: 0,
      stew_effects: Vec::new(),
      contents: None,
      enchants: Vec::new(),
      name: None,
      prior_work: 0,
      potion,
      compass: None,
      custom_potion: None,
      dyed: None,
      trim: None,
      arms: None,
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

  /// Whether this stack is a shulker box, plain or dyed (L1741; R247).
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn is_shulker_box(&self, c: &Content) -> bool {
    is_shulker_item(self.def(c).kind)
  }

  /// Whether this stack may lie in the store of a block of `kind`: a
  /// shulker box may not lie in a shulker box, or one could carry the whole
  /// world in a pocket (the owner, 28 December 2026: "lol bro, you allow
  /// shulker boxes put in shulker boxes"; R733). It is asked wherever
  /// something goes in: by a hand (`Menu::accepts`), by a hopper and by a
  /// dropper. What lay in one before this rule stays and can be taken out.
  pub fn may_lie_in(&self, kind: BlockKind, c: &Content) -> bool {
    !(kind.is_shulker_box() && self.is_shulker_box(c))
  }

  /// Whether the two stacks may merge: same item and same properties,
  /// names and prior work included (R401).
  ///
  /// Room in the target stack is the caller's check.
  pub fn stacks_with(&self, other: &ItemStack) -> bool {
    self.item == other.item
      && self.damage == other.damage
      && self.stew_effects == other.stew_effects
      && self.contents == other.contents
      && same_enchants(&self.enchants, &other.enchants)
      && self.name == other.name
      && self.prior_work == other.prior_work
      && self.potion == other.potion
      && self.compass == other.compass
      && self.custom_potion == other.custom_potion
      && self.dyed == other.dyed
      && self.trim == other.trim
      && self.arms == other.arms
  }

  /// Takes `n` items off this stack into a new stack with the same
  /// properties, shulker contents included.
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
    ItemStack {
      count: n,
      ..self.clone()
    }
  }

  /// The same stack holding `slots` as its shulker box contents (R247).
  ///
  /// Slots that are all empty give no contents, so the result matches
  /// an empty shulker box.
  ///
  /// # Panics
  ///
  /// When the item is not a shulker box, or `slots` does not hold
  /// exactly 27 slots.
  pub fn with_contents(
    mut self,
    slots: Vec<Option<ItemStack>>,
    c: &Content,
  ) -> ItemStack {
    let def = self.def(c);
    assert!(
      is_shulker_item(def.kind),
      "{} is not a shulker box and holds no contents",
      def.name
    );
    assert!(
      slots.len() == SHULKER_SLOTS,
      "a shulker box holds {SHULKER_SLOTS} slots, not {}",
      slots.len()
    );
    self.contents = slots.iter().any(Option::is_some).then_some(slots);
    self
  }

  /// Takes the shulker box contents off this stack, leaving none.
  pub fn take_contents(&mut self) -> Option<Vec<Option<ItemStack>>> {
    self.contents.take()
  }

  /// The same stack holding `enchants` with their levels (R331).
  ///
  /// An empty list gives no enchantments. An Enchanted Book takes every
  /// enchantment (`Enchantment::applies_to`); a plain Book takes none.
  ///
  /// # Panics
  ///
  /// When the item cannot take an enchantment on the list, a level is
  /// outside 1 to the enchantment's maximum, or an enchantment repeats
  /// or conflicts with another on the list.
  pub fn with_enchants(
    mut self,
    enchants: Vec<(Enchantment, u8)>,
    c: &Content,
  ) -> ItemStack {
    let def = self.def(c);
    expect_valid_enchants(def.name, def.kind, &enchants);
    self.enchants = enchants;
    self
  }

  /// The same stack holding the potion type `potion` (R402).
  ///
  /// # Panics
  ///
  /// When the item is not a Potion, Splash Potion, or Lingering Potion.
  pub fn with_potion(
    mut self,
    potion: PotionType,
    c: &Content,
  ) -> ItemStack {
    let def = self.def(c);
    assert!(
      PotionForm::of_item(def.kind).is_some(),
      "{} is not a potion item",
      def.name
    );
    self.potion = Some(potion);
    self
  }

  /// The same stack carrying the custom data `custom`, for a potion item
  /// (potion spec, Overview; R547). Data that holds nothing leaves the
  /// stack with none.
  ///
  /// # Panics
  ///
  /// When the item is not a potion item.
  pub fn with_custom_potion(
    mut self,
    custom: CustomPotion,
    c: &Content,
  ) -> ItemStack {
    let def = self.def(c);
    assert!(
      PotionForm::of_item(def.kind).is_some(),
      "{} is not a potion item",
      def.name
    );
    self.custom_potion = (!custom.is_empty()).then_some(custom);
    self
  }

  /// The colour of the liquid of this potion item (potion spec, Effect
  /// application, Colour; R547), or None when the stack is no potion.
  pub fn potion_color(&self) -> Option<Rgb> {
    self.potion.map(|p| p.color(self.custom_potion.as_ref()))
  }

  /// Every effect a potion stack delivers: those of its type, then its
  /// custom ones (potion spec, Overview; R547). Empty for any other item.
  pub fn potion_effects(&self) -> Vec<PotionEffect> {
    let Some(potion) = self.potion else {
      return Vec::new();
    };
    let mut all = potion.effects();
    if let Some(custom) = &self.custom_potion {
      all.extend(custom.effects.iter().copied());
    }
    all
  }

  /// The same stack bound to `target`, for an Ender Compass (design 6.4;
  /// R533).
  ///
  /// # Panics
  ///
  /// When the item is not an Ender Compass.
  pub fn with_compass(
    mut self,
    target: CompassTarget,
    c: &Content,
  ) -> ItemStack {
    let def = self.def(c);
    assert!(
      def.kind == ItemKind::EnderCompass,
      "{} is not an ender compass",
      def.name
    );
    self.compass = Some(target);
    self
  }

  /// What the stack is called on the screen: the name that an anvil gave it
  /// (Spec 7.7.1), else for a potion item the one that tells what is in it
  /// ("Potion of Healing"; R628), for a shield with arms the one with the
  /// colour of its field ("Red Shield", L2542; R652), else that of its item.
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn shown_name(&self, c: &Content) -> String {
    if let Some(name) = &self.name {
      return name.clone();
    }
    let def = self.def(c);
    match (PotionForm::of_item(def.kind), self.potion) {
      (Some(form), Some(potion)) => potion.base.item_name(form),
      _ => match (def.kind, self.arms) {
        (ItemKind::Shield, Some(arms)) => {
          format!("{} {}", arms.field.display_name(), def.display_name)
        }
        _ => def.display_name.to_string(),
      },
    }
  }

  /// The same stack with the Curse of Vanishing beside its enchantments, as
  /// a kit of the stronghold gives its armour, weapons and tools (the owner;
  /// R666). What the curse does not go on (arrows, cobblestone, potions,
  /// food and the other supplies) stays as it is, so that it stacks with
  /// what the player finds (the owner; R628), and so does a stack that has
  /// the curse.
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn with_vanishing(mut self, c: &Content) -> ItemStack {
    let curse = Enchantment::CurseOfVanishing;
    if self.level_of(curse) > 0 || !curse.applies_to(self.def(c).kind) {
      return self;
    }
    let mut enchants = std::mem::take(&mut self.enchants);
    enchants.push((curse, 1));
    self.with_enchants(enchants, c)
  }

  /// Whether the drop key leaves the stack where it is unless Control is
  /// held: what wears out, so tools, weapons, armour, the Shield and the
  /// Elytra, and the Totem of Undying (the owner's
  /// features/dropping_items.md, R595).
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn drops_with_control_only(&self, c: &Content) -> bool {
    let def = self.def(c);
    def.max_damage > 0 || def.kind == ItemKind::TotemOfUndying
  }

  /// Whether the stack is the Super Ender Pearl, which cannot leave its
  /// player: no drop key, click, block, creature or death takes it from him
  /// (the owner: "You can't remove it from your inventory"; R693).
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn is_super_pearl(&self, c: &Content) -> bool {
    self.def(c).kind == ItemKind::SuperEnderPearl
  }

  /// Whether the stack is destroyed when its holder dies instead of
  /// dropping: one with the Curse of Vanishing (spec 7.7; R535).
  pub fn vanishes_on_death(&self) -> bool {
    self.level_of(Enchantment::CurseOfVanishing) > 0
  }

  /// The level of `e` on the stack, or 0 when the stack lacks it (L3001).
  pub fn level_of(&self, e: Enchantment) -> u8 {
    self
      .enchants
      .iter()
      .find(|&&(x, _)| x == e)
      .map_or(0, |&(_, level)| level)
  }

  /// Whether the enchantment shimmer lies over the stack, on the screen
  /// and in the world (R590): over an item with an enchantment on it or
  /// stored in it, and over the items that have the shimmer without one
  /// (L2383, R693). It never lies over a potion or a tipped arrow, which is
  /// the owner's rule (R547).
  ///
  /// # Panics
  ///
  /// When the item is not registered.
  pub fn shimmers(&self, c: &Content) -> bool {
    let kind = self.def(c).kind;
    PotionForm::of_item(kind).is_none()
      && (!self.enchants.is_empty() || always_shimmers(kind))
  }

  /// Whether the stack may go in the enchanting table's item slot (Spec
  /// 7.9.2): one item, of a kind with an enchantability rating (L2378,
  /// L3080), and with no enchantment yet. APPROX: the spec does not say
  /// how the table treats an enchanted item, so one is refused (R333).
  pub fn takes_enchants(&self, c: &Content) -> bool {
    self.count == 1
      && self.enchants.is_empty()
      && enchantability(self.def(c).kind).is_some()
  }

  /// Adds `amount` durability damage; true when the item breaks.
  ///
  /// Unbreaking ignores each point of the loss with its chance (L4877),
  /// drawn from `rng` once per point. A stack without Unbreaking draws
  /// nothing.
  ///
  /// An item breaks when its damage reaches its durability (Spec
  /// 6.1.2, 6.2.1); the damage then equals the durability and the
  /// caller removes the stack.
  ///
  /// # Panics
  ///
  /// When the item has no durability.
  pub fn wear(&mut self, amount: u16, c: &Content, rng: &mut Rng) -> bool {
    let def = self.def(c);
    assert!(def.max_damage > 0, "{} has no durability to wear", def.name);
    let chance = Enchantment::unbreaking_ignore_chance(
      self.level_of(Enchantment::Unbreaking),
      def.armor.is_some(),
    );
    let taken = landed(amount, chance, rng);
    let total = u32::from(self.damage) + taken;
    if total >= u32::from(def.max_damage) {
      self.damage = def.max_damage;
      return true;
    }
    self.damage = u16::try_from(total).expect("total is below max_damage");
    false
  }

  /// Whether an experience orb can mend the stack: it has Mending, and it
  /// is damaged (L4878; R676). What is whole is never mended, which also
  /// leaves out a book that stores the enchantment. Only an item that
  /// stacks to 1 takes damage, so a damaged stack is one item.
  pub fn wants_mending(&self) -> bool {
    self.damage > 0 && self.level_of(Enchantment::Mending) > 0
  }

  /// Mends the stack with up to `points` of experience, 2 durability for
  /// each, and returns the points that it has no use for (L4878; R676).
  ///
  /// APPROX, our own: points are whole, so an item that lacks a single
  /// durability takes one for it, and the other half of that point is
  /// lost. No document tells of it.
  pub fn mend(&mut self, points: u32) -> u32 {
    let missing = u32::from(self.damage);
    let spent = missing.div_ceil(MEND_PER_POINT).min(points);
    let left = missing.saturating_sub(spent * MEND_PER_POINT);
    self.damage = u16::try_from(left).expect("mending adds no damage");
    points - spent
  }

  /// Whether the next point of wear would break the item: wings in this
  /// state carry no more (the elytra spec, "Item" and "Gliding state";
  /// R558).
  pub fn is_worn_out(&self, c: &Content) -> bool {
    let most = self.def(c).max_damage;
    most > 0 && self.damage + 1 >= most
  }

  /// Writes one slot: a tag (0 empty, 1 stack, 2 stack with shulker
  /// contents, 3 stack with enchantments), then the item name, count,
  /// damage, and stew effects. Tag 2 then writes the contents as a length
  /// and that many slots (architecture 4.2, section 7; R247). Tag 3 then
  /// writes the enchantment count and that many pairs of an enchantment
  /// code and a level, each a `u8` (R331).
  ///
  /// # Panics
  ///
  /// When the item is not registered, its shulker contents do not hold
  /// exactly 27 slots, its enchantments are not valid on its kind, or
  /// it carries both contents and enchantments.
  pub fn encode_slot(
    slot: &Option<ItemStack>,
    w: &mut BinWriter,
    c: &Content,
  ) {
    let Some(stack) = slot else {
      w.u8(SLOT_TAG_EMPTY);
      return;
    };
    if stack.dyed.is_some() || stack.trim.is_some() {
      // R565, R566: the look wraps the ordinary record of the same stack.
      ItemStack::encode_look(stack, w, c);
      return;
    }
    if stack.arms.is_some() {
      // R652: the arms wrap the ordinary record of the same stack.
      ItemStack::encode_arms(stack, w, c);
      return;
    }
    let potion_item = PotionForm::of_item(stack.def(c).kind).is_some();
    assert!(
      stack.potion.is_some() == potion_item,
      "{} holds a potion type only when it is a potion item",
      stack.def(c).name
    );
    let tag = if stack.compass.is_some() {
      assert!(
        stack.def(c).kind == ItemKind::EnderCompass,
        "{} carries a compass target but is not an ender compass",
        stack.def(c).name
      );
      assert!(
        stack.enchants.is_empty(),
        "an ender compass takes no enchantment"
      );
      SLOT_TAG_COMPASS
    } else if stack.contents.is_some() {
      assert!(
        stack.is_shulker_box(c),
        "{} carries contents but is not a shulker box",
        stack.def(c).name
      );
      assert!(
        stack.enchants.is_empty(),
        "{} carries contents and enchantments, which no slot holds",
        stack.def(c).name
      );
      SLOT_TAG_CONTENTS
    } else if !stack.enchants.is_empty() {
      let def = stack.def(c);
      expect_valid_enchants(def.name, def.kind, &stack.enchants);
      SLOT_TAG_ENCHANTED
    } else if stack.potion.is_some() {
      match &stack.custom_potion {
        Some(custom) => {
          assert!(!custom.is_empty(), "custom potion data holds nothing");
          SLOT_TAG_CUSTOM_POTION
        }
        None => SLOT_TAG_POTION,
      }
    } else {
      assert!(
        stack.custom_potion.is_none(),
        "{} carries custom potion data but holds no potion type",
        stack.def(c).name
      );
      SLOT_TAG_PLAIN
    };
    w.u8(tag);
    w.str(stack.def(c).name);
    w.u8(stack.count);
    w.u16(stack.damage);
    encode_stew(&stack.stew_effects, w);
    match &stack.name {
      None => w.bool(false),
      Some(name) => {
        w.bool(true);
        w.str(name);
      }
    }
    w.u32(stack.prior_work);
    if let Some(inner) = &stack.contents {
      assert!(
        inner.len() == SHULKER_SLOTS,
        "shulker contents hold {SHULKER_SLOTS} slots, not {}",
        inner.len()
      );
      let len = u32::try_from(inner.len()).expect("27 slots fit a u32");
      w.u32(len);
      for slot in inner {
        ItemStack::encode_slot(slot, w, c);
      }
    }
    if let Some(target) = &stack.compass {
      target.encode(w);
    }
    if tag == SLOT_TAG_ENCHANTED {
      let n = u8::try_from(stack.enchants.len())
        .expect("at most 43 enchantments fit a u8");
      w.u8(n);
      for &(e, level) in &stack.enchants {
        w.u8(enchant_code(e));
        w.u8(level);
      }
    }
    if let Some(potion) = stack.potion {
      w.u8(potion.code());
    }
    if let Some(custom) = &stack.custom_potion {
      match custom.color {
        None => w.bool(false),
        Some(color) => {
          w.bool(true);
          color.encode(w);
        }
      }
      let n = u8::try_from(custom.effects.len())
        .expect("at most 255 custom effects fit a u8");
      w.u8(n);
      for fx in &custom.effects {
        w.u8(effect_code(fx.effect));
        w.u8(fx.amplifier);
        w.u32(fx.ticks);
      }
    }
  }

  /// Reads one slot written by `encode_slot`.
  ///
  /// An item name the catalog lacks is recorded in
  /// `ctx.unknown_items` and the slot comes back empty (Spec 11.9,
  /// R13). Its enchantments are read with it and dropped with it.
  ///
  /// Shulker contents that hold no stack are read as no contents, as
  /// an empty shulker box carries none (R247).
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` for a tag outside 0 to 9, a
  /// count of 0 or above the max stack, damage the item cannot carry
  /// (a broken or non-durable item), a stew effect that is unknown or
  /// on an item other than Suspicious Stew, a stew field of an unknown
  /// form (`decode_stew`; R596), shulker contents that do
  /// not hold 27 slots, shulker contents on an item that is not a
  /// shulker box, an enchanted slot with no enchantment, an enchantment
  /// code no enchantment has, a level outside 1 to the enchantment's
  /// maximum, an enchantment the item cannot take, or an enchantment
  /// repeated or conflicting with another on the stack (R331).
  pub fn decode_slot(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Option<ItemStack>, CodecError> {
    match r.u8()? {
      SLOT_TAG_ISSUED => ItemStack::decode_issued(r, ctx),
      tag => ItemStack::decode_tagged(tag, r, ctx),
    }
  }

  /// Reads the record that a wrapper holds, as `decode_slot` does. The
  /// wrapper of an old kit stood outside every other (R535), so one in here
  /// is refused, with `what` for the name of the field.
  ///
  /// # Errors
  ///
  /// As `decode_slot`, and `InvalidValue` for the wrapper of an old kit.
  pub(crate) fn decode_wrapped(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
    what: &'static str,
  ) -> Result<Option<ItemStack>, CodecError> {
    match r.u8()? {
      SLOT_TAG_ISSUED => Err(CodecError::InvalidValue {
        what,
        value: u64::from(SLOT_TAG_ISSUED),
      }),
      tag => ItemStack::decode_tagged(tag, r, ctx),
    }
  }

  /// Reads what follows the slot tag `tag`, which is any but that of an old
  /// kit (see `decode_slot`, also for the errors).
  fn decode_tagged(
    tag: u8,
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Option<ItemStack>, CodecError> {
    if tag == SLOT_TAG_EMPTY {
      return Ok(None);
    }
    if tag == SLOT_TAG_LOOK {
      return ItemStack::decode_look(r, ctx);
    }
    if tag == SLOT_TAG_ARMS {
      return ItemStack::decode_arms(r, ctx);
    }
    let known = (SLOT_TAG_PLAIN..=SLOT_TAG_COMPASS).contains(&tag)
      || tag == SLOT_TAG_CUSTOM_POTION;
    if !known {
      return Err(CodecError::InvalidValue {
        what: SLOT_TAG_FIELD,
        value: u64::from(tag),
      });
    }
    let name = r.str(MAX_NAME_BYTES)?;
    let count = r.u8()?;
    let damage = r.u16()?;
    let stew_effects = decode_stew(r)?;
    let custom = if r.bool()? {
      Some(r.str(MAX_NAME_BYTES)?.to_string())
    } else {
      None
    };
    if let Some(text) = &custom {
      let chars = text.chars().count();
      if chars == 0 || chars > ITEM_NAME_CHARS {
        return Err(CodecError::InvalidValue {
          what: NAME_FIELD,
          value: chars as u64,
        });
      }
    }
    let prior_work = r.u32()?;
    let slots = if tag == SLOT_TAG_CONTENTS {
      let len = usize::try_from(r.u32()?)
        .expect("a u32 length fits in usize on supported targets");
      if len != SHULKER_SLOTS {
        return Err(CodecError::InvalidValue {
          what: CONTENTS_FIELD,
          value: len as u64,
        });
      }
      let mut out = Vec::with_capacity(len);
      for _ in 0..len {
        out.push(ItemStack::decode_slot(r, ctx)?);
      }
      Some(out)
    } else {
      None
    };
    let compass = if tag == SLOT_TAG_COMPASS {
      Some(CompassTarget::decode(r)?)
    } else {
      None
    };
    let raw_enchants = if tag == SLOT_TAG_ENCHANTED {
      let n = r.u8()?;
      if n == 0 {
        return Err(CodecError::InvalidValue {
          what: ENCHANT_COUNT_FIELD,
          value: 0,
        });
      }
      let mut pairs = Vec::with_capacity(usize::from(n));
      for _ in 0..n {
        let code = r.u8()?;
        let level = r.u8()?;
        pairs.push((code, level));
      }
      pairs
    } else {
      Vec::new()
    };
    let potion = if tag == SLOT_TAG_POTION || tag == SLOT_TAG_CUSTOM_POTION
    {
      let code = r.u8()?;
      let potion = PotionType::from_code(code).ok_or(
        CodecError::InvalidValue {
          what: POTION_CODE_FIELD,
          value: u64::from(code),
        },
      )?;
      Some(potion)
    } else {
      None
    };
    let custom_potion = if tag == SLOT_TAG_CUSTOM_POTION {
      Some(ItemStack::decode_custom_potion(r)?)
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
    if slots.is_some() && !is_shulker_item(def.kind) {
      return Err(CodecError::InvalidValue {
        what: CONTENTS_ITEM_FIELD,
        value: u64::from(SLOT_TAG_CONTENTS),
      });
    }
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
    if let Some(&(effect, _)) = stew_effects.first() {
      if def.kind != ItemKind::Food(FoodKind::SuspiciousStew) {
        return Err(CodecError::InvalidValue {
          what: EFFECT_FIELD,
          value: u64::from(effect_code(effect)),
        });
      }
    }
    if potion.is_some() != PotionForm::of_item(def.kind).is_some() {
      return Err(CodecError::InvalidValue {
        what: POTION_ITEM_FIELD,
        value: u64::from(tag),
      });
    }
    if compass.is_some() && def.kind != ItemKind::EnderCompass {
      return Err(CodecError::InvalidValue {
        what: COMPASS_ITEM_FIELD,
        value: u64::from(tag),
      });
    }
    let enchants = enchants_from_codes(&raw_enchants)?;
    check_enchants(def.kind, &enchants)?;
    let contents = slots.filter(|s| s.iter().any(Option::is_some));
    Ok(Some(ItemStack {
      item,
      count,
      damage,
      stew_effects,
      contents,
      enchants,
      name: custom,
      prior_work,
      potion,
      compass,
      custom_potion,
      dyed: None,
      trim: None,
      arms: None,
    }))
  }

  /// Reads the custom data that follows the potion type of a custom
  /// potion record (R547).
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` for an effect code no effect has,
  /// or for data that holds neither a colour nor an effect.
  fn decode_custom_potion(
    r: &mut BinReader<'_>,
  ) -> Result<CustomPotion, CodecError> {
    let color = if r.bool()? {
      Some(Rgb::decode(r)?)
    } else {
      None
    };
    let n = r.u8()?;
    let mut effects = Vec::with_capacity(usize::from(n));
    for _ in 0..n {
      let code = r.u8()?;
      let amplifier = r.u8()?;
      let ticks = r.u32()?;
      let effect =
        effect_from_code(code).ok_or(CodecError::InvalidValue {
          what: EFFECT_FIELD,
          value: u64::from(code),
        })?;
      effects.push(PotionEffect {
        effect,
        amplifier,
        ticks,
      });
    }
    let custom = CustomPotion { color, effects };
    if custom.is_empty() {
      return Err(CodecError::InvalidValue {
        what: CUSTOM_POTION_FIELD,
        value: u64::from(n),
      });
    }
    Ok(custom)
  }

  /// Reads the record that follows the tag of an old kit: one ordinary slot
  /// record. What the curse goes on, which is the gear, comes out with the
  /// Curse of Vanishing in place of the mark (`with_vanishing`; R666), and
  /// supplies of a kit from before R628 come out as they are. A record
  /// whose item the catalog lacks comes back empty and is noted in
  /// `ctx.unknown_items`, as any slot's is.
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` when the record is an empty slot or
  /// wrapped a second time.
  fn decode_issued(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Option<ItemStack>, CodecError> {
    let unknown_before = ctx.unknown_items.len();
    match ItemStack::decode_wrapped(r, ctx, ISSUED_FIELD)? {
      Some(stack) => Ok(Some(stack.with_vanishing(ctx.content))),
      None if ctx.unknown_items.len() > unknown_before => Ok(None),
      None => Err(CodecError::InvalidValue {
        what: ISSUED_FIELD,
        value: u64::from(SLOT_TAG_EMPTY),
      }),
    }
  }
}

/// Whether an item of `kind` shimmers with no enchantment on it (L2383;
/// R590). The Written Book, the End Crystal and the Debug Stick of that
/// list are not in the catalog. The Super Ender Pearl shimmers too: its
/// Infinity is a part of what it is and no enchantment on the stack (R693).
fn always_shimmers(kind: ItemKind) -> bool {
  matches!(
    kind,
    ItemKind::Food(FoodKind::EnchantedGoldenApple)
      | ItemKind::ExperienceBottle
      | ItemKind::EnchantedBook
      | ItemKind::NetherStar
      | ItemKind::SuperEnderPearl
  )
}

/// Whether an item of `kind` may carry shulker box contents (R247).
fn is_shulker_item(kind: ItemKind) -> bool {
  match kind {
    ItemKind::Block(block) => block.is_shulker_box(),
    _ => false,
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
    StatusEffect::Speed => EFFECT_CODE_SPEED,
    StatusEffect::Slowness => EFFECT_CODE_SLOWNESS,
    StatusEffect::Strength => EFFECT_CODE_STRENGTH,
    StatusEffect::Weakness => EFFECT_CODE_WEAKNESS,
    StatusEffect::JumpBoost => EFFECT_CODE_JUMP_BOOST,
    StatusEffect::NightVision => EFFECT_CODE_NIGHT_VISION,
    StatusEffect::Invisibility => EFFECT_CODE_INVISIBILITY,
    StatusEffect::InstantHealth => EFFECT_CODE_INSTANT_HEALTH,
    StatusEffect::InstantDamage => EFFECT_CODE_INSTANT_DAMAGE,
    StatusEffect::WaterBreathing => EFFECT_CODE_WATER_BREATHING,
    StatusEffect::SlowFalling => EFFECT_CODE_SLOW_FALLING,
    StatusEffect::Luck => EFFECT_CODE_LUCK,
    StatusEffect::WindCharged => EFFECT_CODE_WIND_CHARGED,
    StatusEffect::Weaving => EFFECT_CODE_WEAVING,
    StatusEffect::Oozing => EFFECT_CODE_OOZING,
    StatusEffect::Infested => EFFECT_CODE_INFESTED,
    StatusEffect::HeroOfTheVillage => EFFECT_CODE_HERO_OF_THE_VILLAGE,
    StatusEffect::Saturation => EFFECT_CODE_SATURATION,
    StatusEffect::Blindness => EFFECT_CODE_BLINDNESS,
    StatusEffect::Wither => EFFECT_CODE_WITHER,
    StatusEffect::Haste => EFFECT_CODE_HASTE,
  }
}

/// The effect whose disk code is `code`, or `None`.
fn effect_from_code(code: u8) -> Option<StatusEffect> {
  StatusEffect::ALL
    .iter()
    .copied()
    .find(|&e| effect_code(e) == code)
}

/// Writes the stew field of a slot record: its form, then the effects
/// (R596). None and one effect give the bytes that the field had before
/// the list came.
///
/// # Panics
///
/// When the list holds more than 255 effects.
fn encode_stew(effects: &[(StatusEffect, u32)], w: &mut BinWriter) {
  match effects.len() {
    0 => w.u8(STEW_NONE),
    1 => w.u8(STEW_ONE),
    n => {
      w.u8(STEW_LIST);
      w.u8(u8::try_from(n).expect("a stew holds at most 255 effects"));
    }
  }
  for &(effect, ticks) in effects {
    w.u8(effect_code(effect));
    w.u32(ticks);
  }
}

/// Reads the stew field of a slot record (R596).
///
/// # Errors
///
/// Any reader error; `InvalidValue` for a form above 2, a list of fewer
/// than two effects, or an effect code that no effect has.
fn decode_stew(
  r: &mut BinReader<'_>,
) -> Result<Vec<(StatusEffect, u32)>, CodecError> {
  let form = r.u8()?;
  let count = match form {
    STEW_NONE | STEW_ONE => form,
    STEW_LIST => r.u8()?,
    _ => 0,
  };
  if form > STEW_LIST || (form == STEW_LIST && count <= STEW_ONE) {
    return Err(CodecError::InvalidValue {
      what: STEW_FORM_FIELD,
      value: u64::from(form),
    });
  }
  let mut effects = Vec::with_capacity(usize::from(count));
  for _ in 0..count {
    let code = r.u8()?;
    let ticks = r.u32()?;
    let effect =
      effect_from_code(code).ok_or(CodecError::InvalidValue {
        what: EFFECT_FIELD,
        value: u64::from(code),
      })?;
    effects.push((effect, ticks));
  }
  Ok(effects)
}

/// The stable disk code of an enchantment in a slot record (R331).
///
/// The codes follow the 7.7 table order, 0 to 42, and are never reused.
/// One arm per enchantment, so a new `Enchantment` fails to compile
/// until it has a code.
fn enchant_code(e: Enchantment) -> u8 {
  match e {
    Enchantment::Protection => 0,
    Enchantment::FireProtection => 1,
    Enchantment::FeatherFalling => 2,
    Enchantment::BlastProtection => 3,
    Enchantment::ProjectileProtection => 4,
    Enchantment::Respiration => 5,
    Enchantment::AquaAffinity => 6,
    Enchantment::Thorns => 7,
    Enchantment::DepthStrider => 8,
    Enchantment::FrostWalker => 9,
    Enchantment::SoulSpeed => 10,
    Enchantment::SwiftSneak => 11,
    Enchantment::Sharpness => 12,
    Enchantment::Smite => 13,
    Enchantment::BaneOfArthropods => 14,
    Enchantment::Knockback => 15,
    Enchantment::FireAspect => 16,
    Enchantment::Looting => 17,
    Enchantment::SweepingEdge => 18,
    Enchantment::Efficiency => 19,
    Enchantment::SilkTouch => 20,
    Enchantment::Unbreaking => 21,
    Enchantment::Fortune => 22,
    Enchantment::Power => 23,
    Enchantment::Punch => 24,
    Enchantment::Flame => 25,
    Enchantment::Infinity => 26,
    Enchantment::LuckOfTheSea => 27,
    Enchantment::Lure => 28,
    Enchantment::Loyalty => 29,
    Enchantment::Impaling => 30,
    Enchantment::Riptide => 31,
    Enchantment::Channeling => 32,
    Enchantment::Multishot => 33,
    Enchantment::QuickCharge => 34,
    Enchantment::Piercing => 35,
    Enchantment::Density => 36,
    Enchantment::Breach => 37,
    Enchantment::WindBurst => 38,
    Enchantment::Lunge => 39,
    Enchantment::Mending => 40,
    Enchantment::CurseOfBinding => 41,
    Enchantment::CurseOfVanishing => 42,
  }
}

/// The enchantment whose disk code is `code`, or `None`.
fn enchant_from_code(code: u8) -> Option<Enchantment> {
  Enchantment::ALL
    .iter()
    .copied()
    .find(|&e| enchant_code(e) == code)
}

/// The enchantments of raw (code, level) pairs read from a slot (R331).
///
/// # Errors
///
/// `InvalidValue` for a code that no enchantment has.
fn enchants_from_codes(
  pairs: &[(u8, u8)],
) -> Result<Vec<(Enchantment, u8)>, CodecError> {
  pairs
    .iter()
    .map(|&(code, level)| {
      let e = enchant_from_code(code).ok_or(CodecError::InvalidValue {
        what: ENCHANT_CODE_FIELD,
        value: u64::from(code),
      })?;
      Ok((e, level))
    })
    .collect()
}

/// Checks the enchantments of a stack of `kind` (R331).
///
/// Each level must be from 1 to the enchantment's maximum (L3001 to
/// L3043), each enchantment must apply to `kind`, and no enchantment may
/// repeat or conflict with one before it on the list (L2993, L4803 to
/// L4809).
///
/// # Errors
///
/// `InvalidValue` naming the first rule the list breaks.
fn check_enchants(
  kind: ItemKind,
  enchants: &[(Enchantment, u8)],
) -> Result<(), CodecError> {
  for (i, &(e, level)) in enchants.iter().enumerate() {
    if level == 0 || level > e.max_level() {
      return Err(CodecError::InvalidValue {
        what: ENCHANT_LEVEL_FIELD,
        value: u64::from(level),
      });
    }
    if !e.applies_to(kind) {
      return Err(CodecError::InvalidValue {
        what: ENCHANT_TARGET_FIELD,
        value: u64::from(enchant_code(e)),
      });
    }
    for &(earlier, _) in &enchants[..i] {
      if earlier == e || earlier.conflicts_with(e) {
        return Err(CodecError::InvalidValue {
          what: ENCHANT_CONFLICT_FIELD,
          value: u64::from(enchant_code(e)),
        });
      }
    }
  }
  Ok(())
}

/// Panics when `enchants` cannot sit on a stack of `kind` (R331).
///
/// # Panics
///
/// When `check_enchants` refuses the list; the message names `name` and
/// the rule.
fn expect_valid_enchants(
  name: &str,
  kind: ItemKind,
  enchants: &[(Enchantment, u8)],
) {
  if let Err(err) = check_enchants(kind, enchants) {
    panic!("{name} cannot carry {enchants:?}: {err:?}");
  }
}

/// Whether two enchantment lists hold the same enchantments at the same
/// levels, in any order (R331).
///
/// Both lists hold no repeats, since every path that builds one checks
/// it.
fn same_enchants(a: &[(Enchantment, u8)], b: &[(Enchantment, u8)]) -> bool {
  a.len() == b.len() && a.iter().all(|pair| b.contains(pair))
}

/// The points of `amount` that land when each point is ignored with
/// `chance` (L4877). Draws once per point when `chance` is above 0.
///
/// # Panics
///
/// When the count of landed points does not fit a u32, which cannot
/// happen for a u16 amount.
fn landed(amount: u16, chance: f64, rng: &mut Rng) -> u32 {
  if chance <= 0.0 {
    return u32::from(amount);
  }
  let ignored = (0..amount).filter(|_| rng.chance(chance)).count();
  let kept = usize::from(amount) - ignored;
  u32::try_from(kept).expect("a u16 amount fits a u32")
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

  fn rng() -> Rng {
    Rng::new(0)
  }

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
    assert!(s.stew_effects.is_empty());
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
    let mut worn = fresh.clone();
    worn.damage = 5;
    assert!(!fresh.stacks_with(&worn));
    let stew = ItemStack::of(ItemKind::Food(FoodKind::SuspiciousStew), 1, c);
    let mut poison = stew.clone();
    poison.stew_effects = vec![(StatusEffect::Poison, 220)];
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
      assert!(!s.wear(1, c, &mut rng()));
      assert_eq!(s.damage, used);
    }
    assert!(s.wear(1, c, &mut rng()));
    assert_eq!(s.damage, 59);
  }

  #[test]
  fn spec_6_3_1_sword_mining_wear_of_2() {
    let c = content();
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Gold);
    let mut s = ItemStack::of(kind, 1, c);
    for _ in 0..15 {
      assert!(!s.wear(2, c, &mut rng()));
    }
    assert_eq!(s.damage, 30);
    assert!(s.wear(2, c, &mut rng()));
    assert_eq!(s.damage, 32);
  }

  #[test]
  fn spec_6_5_4_diamond_helmet_lasts_363_points() {
    let c = content();
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond);
    let mut s = ItemStack::of(kind, 1, c);
    assert!(!s.wear(362, c, &mut rng()));
    assert!(s.wear(1, c, &mut rng()));
  }

  #[test]
  fn wear_of_zero_changes_nothing() {
    let c = content();
    let kind = ItemKind::Shears;
    let mut s = ItemStack::of(kind, 1, c);
    assert!(!s.wear(0, c, &mut rng()));
    assert_eq!(s.damage, 0);
  }

  #[test]
  #[should_panic(expected = "stick has no durability")]
  fn wear_rejects_items_without_durability() {
    let c = content();
    ItemStack::of(ItemKind::Stick, 1, c).wear(1, c, &mut rng());
  }

  /// Wears `s` by `amount` on a stream of `seed` and returns the damage.
  fn damage_after(
    mut s: ItemStack,
    amount: u16,
    seed: u64,
    c: &Content,
  ) -> u16 {
    s.wear(amount, c, &mut Rng::new(seed));
    s.damage
  }

  #[test]
  fn r335_unbreaking_three_ignores_three_quarters_of_a_tool_loss() {
    // [L4877]: non-armour at level 3 ignores 3/4 of each point, so about
    // a quarter of 1200 points lands. The seed fixes the count.
    let c = content();
    let kind = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    let tool = ItemStack::of(kind, 1, c)
      .with_enchants(vec![(Enchantment::Unbreaking, 3)], c);
    let first = damage_after(tool.clone(), 1200, 7, c);
    assert_eq!(first, damage_after(tool.clone(), 1200, 7, c), "seeded");
    assert!((250..=350).contains(&first), "about 300, got {first}");
    let plain = ItemStack::of(kind, 1, c);
    assert_eq!(damage_after(plain, 1200, 7, c), 1200, "no Unbreaking");
  }

  #[test]
  fn r335_unbreaking_one_on_armour_ignores_a_fifth() {
    // [L4877]: armour at level 1 ignores 20 percent of each point, so
    // about 80 percent of 300 points lands (a diamond helmet lasts 363).
    let c = content();
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond);
    let helmet = ItemStack::of(kind, 1, c)
      .with_enchants(vec![(Enchantment::Unbreaking, 1)], c);
    let landed = damage_after(helmet, 300, 11, c);
    assert!((200..=280).contains(&landed), "about 240, got {landed}");
  }

  #[test]
  fn r335_a_stack_without_unbreaking_draws_nothing() {
    // The stream is only read by Unbreaking, so a plain stack leaves it
    // where it was.
    let c = content();
    let mut used = Rng::new(3);
    let mut fresh = Rng::new(3);
    let mut s = ItemStack::of(ItemKind::Shears, 1, c);
    s.wear(5, c, &mut used);
    assert_eq!(used.next_u64(), fresh.next_u64());
  }

  #[test]
  fn r335_level_of_reads_the_stack_and_is_zero_when_absent() {
    let c = content();
    let kind = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron);
    let tool = ItemStack::of(kind, 1, c)
      .with_enchants(vec![(Enchantment::Efficiency, 3)], c);
    assert_eq!(tool.level_of(Enchantment::Efficiency), 3);
    assert_eq!(tool.level_of(Enchantment::Unbreaking), 0);
  }

  #[test]
  fn r402_a_potion_slot_round_trips_with_its_type() {
    use haiku_content::{PotionBase, PotionTier};
    let c = content();
    let regen =
      PotionType::new(PotionBase::Regeneration, PotionTier::Strong);
    let bottle =
      ItemStack::of(ItemKind::Potion, 1, c).with_potion(regen, c);
    assert_eq!(bottle.potion, Some(regen));
    assert_eq!(round_trip(&Some(bottle.clone())), Some(bottle));
    let splash = ItemStack::of(ItemKind::SplashPotion, 1, c);
    let splash = splash.with_potion(regen, c);
    assert_eq!(round_trip(&Some(splash.clone())), Some(splash));
  }

  #[test]
  #[should_panic(expected = "is not a potion item")]
  fn r402_a_potion_type_on_a_stick_is_refused() {
    use haiku_content::{PotionBase, PotionTier};
    let c = content();
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let _stick = ItemStack::of(ItemKind::Stick, 1, c).with_potion(water, c);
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
    assert_eq!(round_trip(&Some(worn.clone())), Some(worn.clone()));
    let mut stew =
      ItemStack::of(ItemKind::Food(FoodKind::SuspiciousStew), 1, c);
    stew.stew_effects = vec![(StatusEffect::FireResistance, 60)];
    assert_eq!(round_trip(&Some(stew.clone())), Some(stew));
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
    w.bool(false);
    w.u32(0);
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

  #[test]
  fn r596_a_stew_of_an_older_save_still_reads() {
    // `raw_slot` writes the record as it was while the field was a flag
    // and one effect.
    let old = decode(&raw_slot("suspicious_stew", 1, 0, Some(4))).0;
    let stew = old.expect("valid").expect("present");
    assert_eq!(stew.stew_effects, [(StatusEffect::Poison, 100)]);
    let mut w = BinWriter::new();
    ItemStack::encode_slot(&Some(stew), &mut w, content());
    let same = raw_slot("suspicious_stew", 1, 0, Some(4));
    assert_eq!(w.into_bytes(), same, "one effect keeps its bytes");
    let plain = decode(&raw_slot("suspicious_stew", 1, 0, None)).0;
    let stew = plain.expect("valid").expect("present");
    assert!(stew.stew_effects.is_empty(), "a stew that is only food");
  }

  #[test]
  fn r596_a_stew_round_trips_with_a_list_of_effects() {
    let kind = ItemKind::Food(FoodKind::SuspiciousStew);
    let mut stew = ItemStack::of(kind, 1, content());
    let all: Vec<(StatusEffect, u32)> =
      StatusEffect::ALL.iter().map(|&effect| (effect, 7)).collect();
    for count in [0, 1, 2, all.len()] {
      stew.stew_effects = all[..count].to_vec();
      assert_eq!(round_trip(&Some(stew.clone())), Some(stew.clone()));
    }
  }

  #[test]
  fn r596_a_stew_field_of_another_form_is_refused() {
    let raw = |form: &[u8]| {
      let mut w = BinWriter::new();
      w.u8(SLOT_TAG_PLAIN);
      w.str("suspicious_stew");
      w.u8(1);
      w.u16(0);
      for &byte in form {
        w.u8(byte);
      }
      decode(&w.into_bytes()).0
    };
    let refused = |value: u64| -> Result<Option<ItemStack>, CodecError> {
      Err(CodecError::InvalidValue {
        what: STEW_FORM_FIELD,
        value,
      })
    };
    assert_eq!(raw(&[3]), refused(3), "no such form");
    assert_eq!(raw(&[STEW_LIST, 1]), refused(2), "a list of one");
  }

  fn shulker_kind() -> ItemKind {
    ItemKind::Block(BlockKind::ShulkerBox)
  }

  fn empty_slots() -> Vec<Option<ItemStack>> {
    vec![None; SHULKER_SLOTS]
  }

  /// A record head with tag `tag`, a count of 1, no damage, and no stew
  /// effect: the bytes before any shulker contents.
  fn raw_head(tag: u8, name: &str) -> BinWriter {
    let mut w = BinWriter::new();
    w.u8(tag);
    w.str(name);
    w.u8(1);
    w.u16(0);
    w.bool(false);
    w.bool(false);
    w.u32(0);
    w
  }

  /// A tag 2 record of `name` whose contents claim `len` empty slots.
  fn raw_contents(name: &str, len: u32) -> Vec<u8> {
    let mut w = raw_head(SLOT_TAG_CONTENTS, name);
    w.u32(len);
    for _ in 0..len {
      w.u8(SLOT_TAG_EMPTY);
    }
    w.into_bytes()
  }

  #[test]
  fn r247_a_shulker_with_two_stacks_round_trips_as_tag_2() {
    let c = content();
    let mut slots = empty_slots();
    slots[0] = Some(ItemStack::of(ItemKind::Stick, 5, c));
    slots[26] = Some(ItemStack::of(ItemKind::Bucket, 16, c));
    let shulker =
      ItemStack::of(shulker_kind(), 1, c).with_contents(slots, c);
    let mut w = BinWriter::new();
    ItemStack::encode_slot(&Some(shulker.clone()), &mut w, c);
    assert_eq!(w.into_bytes()[0], SLOT_TAG_CONTENTS);
    assert_eq!(round_trip(&Some(shulker.clone())), Some(shulker));
  }

  #[test]
  fn r247_tags_zero_and_one_still_decode() {
    assert_eq!(decode(&[SLOT_TAG_EMPTY]).0, Ok(None));
    let stick = decode(&raw_slot("stick", 3, 0, None)).0;
    let stick = stick.expect("valid").expect("present");
    assert_eq!((stick.count, stick.contents.is_none()), (3, true));
  }

  #[test]
  fn r247_an_unknown_tag_is_rejected() {
    // Tag 7 is the custom potion tag since R547, tag 8 the look tag since
    // R565 and tag 9 the arms tag since R652, so 10 is the first tag no
    // slot uses.
    assert_eq!(
      decode(&[10]).0,
      Err(CodecError::InvalidValue {
        what: SLOT_TAG_FIELD,
        value: 10,
      })
    );
  }

  #[test]
  fn r247_contents_on_a_non_shulker_item_are_rejected() {
    let bad = decode(&raw_contents("stick", 27)).0;
    assert_eq!(
      bad,
      Err(CodecError::InvalidValue {
        what: CONTENTS_ITEM_FIELD,
        value: u64::from(SLOT_TAG_CONTENTS),
      })
    );
  }

  #[test]
  fn r247_contents_of_the_wrong_length_are_rejected() {
    let bad = decode(&raw_contents("shulker_box", 26)).0;
    assert_eq!(
      bad,
      Err(CodecError::InvalidValue {
        what: CONTENTS_FIELD,
        value: 26,
      })
    );
  }

  #[test]
  fn r247_an_unknown_shulker_item_consumes_its_contents() {
    let (out, unknown) = decode(&raw_contents("netherrack_wand", 27));
    assert_eq!(out, Ok(None));
    assert_eq!(unknown, vec!["netherrack_wand".to_string()]);
  }

  #[test]
  fn r247_all_empty_contents_decode_as_an_empty_box() {
    let shulker = decode(&raw_contents("shulker_box", 27)).0;
    let shulker = shulker.expect("valid").expect("present");
    assert_eq!(shulker.contents, None);
  }

  #[test]
  #[should_panic(expected = "stick is not a shulker box")]
  fn r247_with_contents_rejects_a_non_shulker() {
    let c = content();
    ItemStack::of(ItemKind::Stick, 1, c).with_contents(empty_slots(), c);
  }

  #[test]
  #[should_panic(expected = "a shulker box holds 27 slots, not 26")]
  fn r247_with_contents_rejects_the_wrong_slot_count() {
    let c = content();
    ItemStack::of(shulker_kind(), 1, c).with_contents(vec![None; 26], c);
  }

  #[test]
  fn r247_all_empty_contents_normalise_to_none() {
    let c = content();
    let shulker =
      ItemStack::of(shulker_kind(), 1, c).with_contents(empty_slots(), c);
    assert_eq!(shulker.contents, None);
  }

  #[test]
  fn r247_take_contents_leaves_the_box_empty() {
    let c = content();
    let mut slots = empty_slots();
    slots[3] = Some(ItemStack::of(ItemKind::Flint, 2, c));
    let mut shulker =
      ItemStack::of(shulker_kind(), 1, c).with_contents(slots.clone(), c);
    assert_eq!(shulker.take_contents(), Some(slots));
    assert_eq!(shulker.contents, None);
    assert_eq!(shulker.take_contents(), None);
  }

  #[test]
  fn r247_stacks_with_needs_equal_contents() {
    let c = content();
    let empty = ItemStack::of(shulker_kind(), 1, c);
    let mut slots = empty_slots();
    slots[4] = Some(ItemStack::of(ItemKind::Stick, 1, c));
    let full = empty.clone().with_contents(slots.clone(), c);
    assert!(!empty.stacks_with(&full));
    assert!(!full.stacks_with(&empty));
    slots[4] = Some(ItemStack::of(ItemKind::Stick, 2, c));
    let other = empty.clone().with_contents(slots, c);
    assert!(!full.stacks_with(&other));
    assert!(full.stacks_with(&full.clone()));
  }

  /// A tag 3 record of `name` with `count`, no damage, no stew effect,
  /// and the raw enchantment pairs `pairs` (R331).
  fn raw_enchanted(name: &str, count: u8, pairs: &[(u8, u8)]) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.u8(SLOT_TAG_ENCHANTED);
    w.str(name);
    w.u8(count);
    w.u16(0);
    w.bool(false);
    w.bool(false);
    w.u32(0);
    w.u8(u8::try_from(pairs.len()).expect("a short test list"));
    for &(code, level) in pairs {
      w.u8(code);
      w.u8(level);
    }
    w.into_bytes()
  }

  #[test]
  fn r331_a_fresh_stack_has_no_enchantments() {
    let c = content();
    assert!(ItemStack::of(ItemKind::Stick, 1, c).enchants.is_empty());
    assert!(ItemStack::of(ItemKind::Book, 1, c).enchants.is_empty());
  }

  #[test]
  fn r590_enchanted_items_and_the_four_of_the_list_shimmer() {
    // [L2383] Every item of the catalog without an enchantment, one by
    // one, against those of the list that exist here.
    let c = content();
    let listed = [
      ItemKind::Food(FoodKind::EnchantedGoldenApple),
      ItemKind::ExperienceBottle,
      ItemKind::EnchantedBook,
      ItemKind::NetherStar,
      // The owner's own, which is not in the list (R693).
      ItemKind::SuperEnderPearl,
    ];
    for def in c.items.all() {
      let plain = ItemStack::of(def.kind, 1, c);
      let wanted = listed.contains(&def.kind);
      assert_eq!(plain.shimmers(c), wanted, "{}", def.name);
    }
    let sword = iron_sword(c);
    assert!(!sword.shimmers(c), "a plain sword");
    let sharp = sword.with_enchants(vec![(Enchantment::Sharpness, 1)], c);
    assert!(sharp.shimmers(c), "an enchanted sword");
  }

  #[test]
  fn r590_no_potion_and_no_tipped_arrow_ever_shimmers() {
    // The owner's rule (R547), also for a stack that is put together by
    // hand with an enchantment that no potion can take.
    let c = content();
    for kind in [
      ItemKind::Potion,
      ItemKind::SplashPotion,
      ItemKind::LingeringPotion,
      ItemKind::TippedArrow,
    ] {
      let mut stack = ItemStack::of(kind, 1, c);
      stack.enchants.push((Enchantment::Unbreaking, 1));
      assert!(!stack.shimmers(c), "{kind:?}");
    }
  }

  #[test]
  fn r331_a_tag_3_stack_round_trips() {
    let c = content();
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let blade = ItemStack::of(sword, 1, c).with_enchants(
      vec![(Enchantment::Sharpness, 3), (Enchantment::Unbreaking, 2)],
      c,
    );
    let mut w = BinWriter::new();
    ItemStack::encode_slot(&Some(blade.clone()), &mut w, c);
    assert_eq!(w.into_bytes()[0], SLOT_TAG_ENCHANTED);
    assert_eq!(round_trip(&Some(blade.clone())), Some(blade));
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c).with_enchants(
      vec![(Enchantment::Mending, 1), (Enchantment::Protection, 4)],
      c,
    );
    assert_eq!(round_trip(&Some(book.clone())), Some(book));
  }

  #[test]
  fn r331_tags_zero_to_two_read_as_before() {
    let c = content();
    assert_eq!(decode(&[SLOT_TAG_EMPTY]).0, Ok(None));
    let stick = decode(&raw_slot("stick", 3, 0, None)).0;
    let stick = stick.expect("valid").expect("present");
    assert!(stick.enchants.is_empty());
    let shulker = decode(&raw_contents("shulker_box", 27)).0;
    let shulker = shulker.expect("valid").expect("present");
    assert!(shulker.enchants.is_empty());
    let mut w = BinWriter::new();
    let plain = Some(ItemStack::of(ItemKind::Stick, 1, c));
    ItemStack::encode_slot(&plain, &mut w, c);
    assert_eq!(w.into_bytes()[0], SLOT_TAG_PLAIN);
  }

  #[test]
  fn r331_an_unknown_enchantment_code_is_refused() {
    let bytes = raw_enchanted("iron_sword", 1, &[(43, 1)]);
    assert_eq!(
      decode(&bytes).0,
      Err(CodecError::InvalidValue {
        what: ENCHANT_CODE_FIELD,
        value: 43,
      })
    );
  }

  #[test]
  fn r331_a_level_outside_1_to_the_maximum_is_refused() {
    let sharp = code_of(Enchantment::Sharpness);
    assert_eq!(
      decode(&raw_enchanted("iron_sword", 1, &[(sharp, 6)])).0,
      Err(CodecError::InvalidValue {
        what: ENCHANT_LEVEL_FIELD,
        value: 6,
      })
    );
    assert_eq!(
      decode(&raw_enchanted("iron_sword", 1, &[(sharp, 0)])).0,
      Err(CodecError::InvalidValue {
        what: ENCHANT_LEVEL_FIELD,
        value: 0,
      })
    );
    let top = raw_enchanted("iron_sword", 1, &[(sharp, 5)]);
    assert!(decode(&top).0.is_ok(), "level 5 is the maximum");
  }

  #[test]
  fn r331_an_enchantment_the_item_cannot_take_is_refused() {
    let protection = code_of(Enchantment::Protection);
    assert_eq!(
      decode(&raw_enchanted("iron_sword", 1, &[(protection, 1)])).0,
      Err(CodecError::InvalidValue {
        what: ENCHANT_TARGET_FIELD,
        value: u64::from(protection),
      })
    );
    // A plain Book takes no enchantment (L3090): it is not enchanted.
    let mending = code_of(Enchantment::Mending);
    assert_eq!(
      decode(&raw_enchanted("book", 1, &[(mending, 1)])).0,
      Err(CodecError::InvalidValue {
        what: ENCHANT_TARGET_FIELD,
        value: u64::from(mending),
      })
    );
  }

  #[test]
  fn r331_conflicting_or_repeated_enchantments_are_refused() {
    // [L4803] Damage group: Sharpness and Smite exclude each other.
    let smite = code_of(Enchantment::Smite);
    let sharp = code_of(Enchantment::Sharpness);
    assert_eq!(
      decode(&raw_enchanted("iron_sword", 1, &[(sharp, 1), (smite, 1)])).0,
      Err(CodecError::InvalidValue {
        what: ENCHANT_CONFLICT_FIELD,
        value: u64::from(smite),
      })
    );
    // [L4803] Armour protection: Protection and Fire Protection.
    let fire = code_of(Enchantment::FireProtection);
    let protection = code_of(Enchantment::Protection);
    let bad = raw_enchanted("iron_boots", 1, &[(protection, 1), (fire, 1)]);
    assert!(matches!(
      decode(&bad).0,
      Err(CodecError::InvalidValue { what, .. })
        if what == ENCHANT_CONFLICT_FIELD
    ));
    // A repeat is refused even where the pair alone would be fine.
    let repeat = raw_enchanted("iron_sword", 1, &[(sharp, 1), (sharp, 2)]);
    assert_eq!(
      decode(&repeat).0,
      Err(CodecError::InvalidValue {
        what: ENCHANT_CONFLICT_FIELD,
        value: u64::from(sharp),
      })
    );
  }

  #[test]
  fn r331_a_slot_with_no_enchantment_is_refused() {
    assert_eq!(
      decode(&raw_enchanted("iron_sword", 1, &[])).0,
      Err(CodecError::InvalidValue {
        what: ENCHANT_COUNT_FIELD,
        value: 0,
      })
    );
  }

  #[test]
  fn r331_an_unknown_enchanted_item_is_dropped_with_its_enchantments() {
    let bytes = raw_enchanted("netherrack_wand", 1, &[(200, 1)]);
    let (out, unknown) = decode(&bytes);
    assert_eq!(out, Ok(None));
    assert_eq!(unknown, vec!["netherrack_wand".to_string()]);
  }

  #[test]
  fn r331_the_enchanted_book_stacks_to_1() {
    let c = content();
    assert_eq!(max_of(ItemKind::EnchantedBook), 1);
    let one = ItemStack::of(ItemKind::EnchantedBook, 1, c);
    assert_eq!(one.count, 1);
    let mending = vec![(Enchantment::Mending, 1)];
    let other = vec![(Enchantment::Protection, 1)];
    let a = one.clone().with_enchants(mending.clone(), c);
    let b = one.clone().with_enchants(other, c);
    assert!(!a.stacks_with(&b), "different enchantments do not merge");
    assert!(a.stacks_with(&a.clone()));
  }

  #[test]
  #[should_panic(expected = "holds 1 to 1 items, not 2")]
  fn r331_two_enchanted_books_do_not_fit_one_stack() {
    ItemStack::of(ItemKind::EnchantedBook, 2, content());
  }

  #[test]
  fn r331_a_stack_of_two_enchanted_books_is_refused_on_decode() {
    let bytes = raw_enchanted("enchanted_book", 2, &[(40, 1)]);
    assert_eq!(
      decode(&bytes).0,
      Err(CodecError::InvalidValue {
        what: COUNT_FIELD,
        value: 2,
      })
    );
  }

  #[test]
  #[should_panic(expected = "enchantment target")]
  fn r331_a_plain_book_cannot_take_an_enchantment() {
    let c = content();
    let book = ItemStack::of(ItemKind::Book, 1, c);
    book.with_enchants(vec![(Enchantment::Mending, 1)], c);
  }

  #[test]
  #[should_panic(expected = "enchantment target")]
  fn r331_encode_refuses_a_hand_built_bad_enchantment() {
    let c = content();
    let mut stick = ItemStack::of(ItemKind::Stick, 1, c);
    stick.enchants = vec![(Enchantment::Mending, 1)];
    let mut w = BinWriter::new();
    ItemStack::encode_slot(&Some(stick), &mut w, c);
  }

  #[test]
  fn r331_stacks_with_compares_the_enchantments_in_any_order() {
    let c = content();
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let plain = ItemStack::of(kind, 1, c);
    let sharp = |level| vec![(Enchantment::Sharpness, level)];
    let sharp2 = plain.clone().with_enchants(sharp(2), c);
    let sharp3 = plain.clone().with_enchants(sharp(3), c);
    let both_a = plain.clone().with_enchants(
      vec![(Enchantment::Sharpness, 2), (Enchantment::Unbreaking, 1)],
      c,
    );
    let both_b = plain.clone().with_enchants(
      vec![(Enchantment::Unbreaking, 1), (Enchantment::Sharpness, 2)],
      c,
    );
    assert!(!plain.stacks_with(&sharp2));
    assert!(!sharp2.stacks_with(&sharp3));
    assert!(both_a.stacks_with(&both_b));
    assert!(!both_a.stacks_with(&sharp2));
  }

  #[test]
  fn r331_enchant_codes_follow_the_table_order() {
    for (i, e) in Enchantment::ALL.iter().enumerate() {
      assert_eq!(usize::from(enchant_code(*e)), i, "{e:?} (R331)");
      assert_eq!(enchant_from_code(enchant_code(*e)), Some(*e));
    }
    assert_eq!(enchant_from_code(43), None);
  }

  #[test]
  fn r333_takes_enchants_is_one_enchantable_unenchanted_item() {
    // [L2378][L3080] a rating is needed; one item; no enchantment yet.
    let c = Content::get();
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let one = ItemStack::of(sword, 1, c);
    assert!(one.takes_enchants(c));
    // A Book stacks, so a stack of two can be built (a sword cannot).
    let two = ItemStack::of(ItemKind::Book, 2, c);
    assert!(!two.takes_enchants(c), "a stack of two (R333)");
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert!(!stick.takes_enchants(c), "no rating");
    let enchanted = one.clone().with_enchants(
      vec![(Enchantment::Sharpness, 1)],
      c,
    );
    assert!(!enchanted.takes_enchants(c), "already enchanted (R333)");
    let book = ItemStack::of(ItemKind::Book, 1, c);
    assert!(book.takes_enchants(c), "a book has rating 1 (L2378)");
  }

  fn code_of(e: Enchantment) -> u8 {
    enchant_code(e)
  }

  fn iron_sword(c: &Content) -> ItemStack {
    use haiku_content::{ToolKind, ToolMaterial};
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    ItemStack::of(kind, 1, c)
  }

  /// A plain stick record whose name box holds `custom` (R401).
  fn named_record(custom: &str) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.u8(SLOT_TAG_PLAIN);
    w.str("stick");
    w.u8(1);
    w.u16(0);
    w.bool(false);
    w.bool(true);
    w.str(custom);
    w.u32(0);
    w.into_bytes()
  }

  #[test]
  fn r401_a_name_and_prior_work_round_trip() {
    let c = content();
    let mut named = iron_sword(c);
    named.name = Some("Blade".to_string());
    named.prior_work = 7;
    assert_eq!(round_trip(&Some(named.clone())), Some(named));
  }

  #[test]
  fn r401_a_name_on_an_enchanted_stack_round_trips_with_both() {
    let c = content();
    let mut sword =
      iron_sword(c).with_enchants(vec![(Enchantment::Sharpness, 2)], c);
    sword.name = Some("Edge".to_string());
    sword.prior_work = 1;
    assert_eq!(round_trip(&Some(sword.clone())), Some(sword));
  }

  #[test]
  fn r401_a_blank_or_long_name_is_rejected_on_decode() {
    let blank = decode(&named_record("")).0;
    assert!(blank.is_err(), "a blank name is not a name");
    let long = "x".repeat(ITEM_NAME_CHARS + 1);
    let too_long = decode(&named_record(&long)).0;
    assert!(too_long.is_err(), "51 characters is too long");
    let fits = "x".repeat(ITEM_NAME_CHARS);
    assert!(decode(&named_record(&fits)).0.is_ok(), "50 is the limit");
  }

  #[test]
  fn r401_names_and_prior_work_keep_a_stack_apart() {
    let c = content();
    let plain = ItemStack::of(ItemKind::Stick, 1, c);
    let mut named = plain.clone();
    named.name = Some("Wand".to_string());
    assert!(!plain.stacks_with(&named), "a name keeps stacks apart");
    let mut worked = plain.clone();
    worked.prior_work = 3;
    assert!(!plain.stacks_with(&worked), "prior work keeps them apart");
  }

  fn compass_target() -> CompassTarget {
    CompassTarget {
      door: haiku_core::BlockPos::new(1200, 68, -3400),
      dimension: haiku_core::DimensionId::Overworld,
    }
  }

  #[test]
  fn r533_a_bound_compass_round_trips_as_tag_5() {
    let c = content();
    let bound = ItemStack::of(ItemKind::EnderCompass, 1, c)
      .with_compass(compass_target(), c);
    let mut w = BinWriter::new();
    ItemStack::encode_slot(&Some(bound.clone()), &mut w, c);
    assert_eq!(w.into_bytes()[0], SLOT_TAG_COMPASS);
    assert_eq!(round_trip(&Some(bound.clone())), Some(bound));
  }

  #[test]
  fn r533_an_unbound_compass_stays_a_plain_tag_1_record() {
    let c = content();
    let bare = ItemStack::of(ItemKind::EnderCompass, 1, c);
    assert_eq!(bare.compass, None);
    let mut w = BinWriter::new();
    ItemStack::encode_slot(&Some(bare.clone()), &mut w, c);
    assert_eq!(w.into_bytes()[0], SLOT_TAG_PLAIN);
    assert_eq!(round_trip(&Some(bare.clone())), Some(bare));
  }

  #[test]
  fn r533_a_target_keeps_compasses_apart_and_survives_a_split_clone() {
    let c = content();
    let bare = ItemStack::of(ItemKind::EnderCompass, 1, c);
    let bound = bare.clone().with_compass(compass_target(), c);
    assert!(!bare.stacks_with(&bound), "bound and bare do not merge");
    assert!(bound.stacks_with(&bound.clone()));
    assert_eq!(bound.clone().compass, Some(compass_target()));
  }

  #[test]
  #[should_panic(expected = "not an ender compass")]
  fn r533_a_stick_takes_no_target() {
    let c = content();
    let _ = ItemStack::of(ItemKind::Stick, 1, c)
      .with_compass(compass_target(), c);
  }

  #[test]
  fn r533_a_target_on_another_item_is_refused_on_decode() {
    let mut w = raw_head(SLOT_TAG_COMPASS, "stick");
    compass_target().encode(&mut w);
    assert!(decode(&w.into_bytes()).0.is_err());
  }

  #[test]
  fn r533_tags_0_to_4_still_decode_with_no_target() {
    let bytes = raw_head(SLOT_TAG_PLAIN, "stick").into_bytes();
    let out = decode(&bytes).0.expect("decodes").expect("a stack");
    assert_eq!(out.compass, None);
  }

  fn diamond_helmet(c: &Content) -> ItemStack {
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond);
    ItemStack::of(kind, 1, c)
  }

  /// The record that a kit of before R666 gave `stack`: the old tag, then
  /// the ordinary record.
  fn old_kit_record(stack: &ItemStack) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.u8(SLOT_TAG_ISSUED);
    ItemStack::encode_slot(&Some(stack.clone()), &mut w, content());
    w.into_bytes()
  }

  #[test]
  fn r666_gear_of_an_old_kit_comes_out_with_the_curse_and_is_the_same() {
    let c = content();
    let mut bow = ItemStack::of(ItemKind::Bow, 1, c);
    bow.damage = 12;
    let helmet = diamond_helmet(c)
      .with_enchants(vec![(Enchantment::Protection, 3)], c);
    let mut shield = ItemStack::of(ItemKind::Shield, 1, c);
    shield.name = Some("Wall".to_string());
    for stack in [bow, helmet, shield] {
      let bytes = old_kit_record(&stack);
      assert_eq!(bytes[0], 6, "the tag that saves hold");
      let back = decode(&bytes).0.expect("decodes").expect("a stack");
      assert_eq!(back.level_of(Enchantment::CurseOfVanishing), 1);
      assert_eq!(back, stack.clone().with_vanishing(c));
      let mut bare = back.clone();
      bare.enchants.pop();
      assert_eq!(bare, stack, "nothing else has changed");
      // It is written as any enchanted stack is, and reads the same.
      let mut w = BinWriter::new();
      ItemStack::encode_slot(&Some(back.clone()), &mut w, c);
      assert_eq!(w.into_bytes()[0], SLOT_TAG_ENCHANTED);
      assert_eq!(round_trip(&Some(back.clone())), Some(back));
    }
  }

  #[test]
  fn r666_the_curse_is_put_on_once_and_beside_the_others() {
    let c = content();
    let curse = Enchantment::CurseOfVanishing;
    let sharp = vec![(Enchantment::Protection, 3)];
    let once = diamond_helmet(c).with_enchants(sharp, c).with_vanishing(c);
    let want = [(Enchantment::Protection, 3), (curse, 1)];
    assert_eq!(once.enchants, want);
    assert_eq!(once.clone().with_vanishing(c), once);
  }

  #[test]
  fn r628_supplies_of_an_older_kit_lose_their_mark_when_they_are_read() {
    let c = content();
    let arrows = ItemStack::of(ItemKind::Arrow, 16, c);
    let potion = ItemStack::of(ItemKind::Potion, 1, c)
      .with_potion(
        PotionType::new(PotionBase::Healing, PotionTier::Strong),
        c,
      );
    let compass = ItemStack::of(ItemKind::EnderCompass, 1, c)
      .with_compass(compass_target(), c);
    for stack in [arrows, potion, compass] {
      assert_eq!(stack.clone().with_vanishing(c), stack, "no curse on it");
      let bytes = old_kit_record(&stack);
      let back = decode(&bytes).0.expect("decodes").expect("a stack");
      assert_eq!(back, stack);
      assert!(back.stacks_with(&stack), "it stacks with what he finds");
    }
  }

  #[test]
  fn r628_a_potion_is_called_by_what_is_in_it() {
    let c = content();
    let of = |kind: ItemKind, base: PotionBase| {
      let potion = PotionType::new(base, PotionTier::Normal);
      ItemStack::of(kind, 1, c).with_potion(potion, c).shown_name(c)
    };
    let rows = [
      (ItemKind::Potion, PotionBase::Healing, "Potion of Healing"),
      (ItemKind::Potion, PotionBase::Water, "Water Bottle"),
      (ItemKind::Potion, PotionBase::Awkward, "Awkward Potion"),
      (
        ItemKind::SplashPotion,
        PotionBase::Poison,
        "Splash Potion of Poison",
      ),
      (
        ItemKind::LingeringPotion,
        PotionBase::SlowFalling,
        "Lingering Potion of Slow Falling",
      ),
      (
        ItemKind::TippedArrow,
        PotionBase::Slowness,
        "Tipped Arrow of Slowness",
      ),
    ];
    for (kind, base, name) in rows {
      assert_eq!(of(kind, base), name);
    }
    let mut stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert_eq!(stick.shown_name(c), "Stick");
    stick.name = Some("Wand".to_string());
    assert_eq!(stick.shown_name(c), "Wand", "the anvil's name comes first");
  }

  #[test]
  fn r535_an_issued_record_with_no_stack_or_a_second_mark_is_refused() {
    let mut empty = BinWriter::new();
    empty.u8(SLOT_TAG_ISSUED);
    empty.u8(SLOT_TAG_EMPTY);
    assert!(decode(&empty.into_bytes()).0.is_err());
    let mut twice = BinWriter::new();
    twice.u8(SLOT_TAG_ISSUED);
    twice.u8(SLOT_TAG_ISSUED);
    twice.u8(SLOT_TAG_PLAIN);
    twice.str("bow");
    twice.u8(1);
    twice.u16(0);
    twice.bool(false);
    twice.bool(false);
    twice.u32(0);
    assert!(decode(&twice.into_bytes()).0.is_err());
  }

  #[test]
  fn r535_an_issued_record_of_an_unknown_item_is_reported_and_empty() {
    let mut w = BinWriter::new();
    w.u8(SLOT_TAG_ISSUED);
    w.u8(SLOT_TAG_PLAIN);
    w.str("netherrack_wand");
    w.u8(1);
    w.u16(0);
    w.bool(false);
    w.bool(false);
    w.u32(0);
    let (out, unknown) = decode(&w.into_bytes());
    assert_eq!(out, Ok(None));
    assert_eq!(unknown, vec!["netherrack_wand".to_string()]);
  }

  #[test]
  fn r666_only_the_curse_makes_a_stack_vanish_on_death() {
    let c = content();
    assert!(!diamond_helmet(c).vanishes_on_death());
    assert!(diamond_helmet(c).with_vanishing(c).vanishes_on_death());
    let coal = ItemStack::of(ItemKind::Coal, 1, c).with_vanishing(c);
    assert!(!coal.vanishes_on_death());
  }

  /// A potion record written the way a save of R402 wrote it: the plain
  /// layout, then the type code.
  fn old_potion_record(name: &str, code: u8) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.u8(SLOT_TAG_POTION);
    w.str(name);
    w.u8(1);
    w.u16(0);
    w.bool(false);
    w.bool(false);
    w.u32(0);
    w.u8(code);
    w.into_bytes()
  }

  #[test]
  fn r547_an_old_potion_save_keeps_its_meaning() {
    // Code 4 * 3 + 1 was the long Night Vision potion in R402.
    let (out, _) = decode(&old_potion_record("potion", 13));
    let stack = out.expect("decodes").expect("a stack");
    let want = PotionType::new(PotionBase::NightVision, PotionTier::Long);
    assert_eq!(stack.potion, Some(want));
    assert_eq!(stack.custom_potion, None);
    // The splash form of the same type, and Slowness (code 9 * 3).
    let (out, _) = decode(&old_potion_record("splash_potion", 27));
    let stack = out.expect("decodes").expect("a stack");
    let slow = PotionType::new(PotionBase::Slowness, PotionTier::Normal);
    assert_eq!(stack.potion, Some(slow));
  }

  #[test]
  fn r547_a_custom_potion_round_trips_with_its_name() {
    let c = content();
    let custom = CustomPotion {
      color: Some(Rgb::from_hex(0x123456)),
      effects: vec![
        PotionEffect {
          effect: StatusEffect::Luck,
          amplifier: 2,
          ticks: 1234,
        },
        PotionEffect {
          effect: StatusEffect::Oozing,
          amplifier: 0,
          ticks: 20,
        },
      ],
    };
    let mut potion = ItemStack::of(ItemKind::SplashPotion, 1, c)
      .with_potion(
        PotionType::new(PotionBase::Healing, PotionTier::Strong),
        c,
      )
      .with_custom_potion(custom, c);
    potion.name = Some("Odd brew".to_string());
    assert_eq!(round_trip(&Some(potion.clone())), Some(potion));
  }

  #[test]
  fn r547_custom_data_blocks_stacking_and_empty_data_is_none() {
    let c = content();
    let plain = ItemStack::of(ItemKind::TippedArrow, 8, c);
    let tinted = plain.clone().with_custom_potion(
      CustomPotion {
        color: Some(Rgb::from_hex(0xFF00FF)),
        effects: Vec::new(),
      },
      c,
    );
    assert!(!plain.stacks_with(&tinted));
    let empty = plain.clone().with_custom_potion(
      CustomPotion {
        color: None,
        effects: Vec::new(),
      },
      c,
    );
    assert_eq!(empty.custom_potion, None);
    assert!(plain.stacks_with(&empty));
  }

  #[test]
  fn r547_a_tipped_arrow_stacks_to_64_and_keeps_its_type() {
    let c = content();
    assert_eq!(max_of(ItemKind::TippedArrow), 64);
    let poison = PotionType::new(PotionBase::Poison, PotionTier::Long);
    let arrows = ItemStack::of(ItemKind::TippedArrow, 40, c)
      .with_potion(poison, c);
    assert_eq!(round_trip(&Some(arrows.clone())), Some(arrows));
  }

  /// An Iron Pickaxe with Mending that lacks `damage` durability.
  fn r676_pickaxe(damage: u16) -> ItemStack {
    let c = content();
    let kind = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron);
    let mending = vec![(Enchantment::Mending, 1)];
    let mut stack = ItemStack::of(kind, 1, c).with_enchants(mending, c);
    stack.damage = damage;
    stack
  }

  #[test]
  fn r676_a_point_mends_two_durability_and_the_rest_comes_back() {
    // The damage, the points, the damage afterwards, and what is left.
    let cases = [
      (100, 7, 86, 0),
      (100, 50, 0, 0),
      (100, 73, 0, 23),
      // An odd rest takes a whole point.
      (1, 1, 0, 0),
      (1, 3, 0, 2),
      (5, 2, 1, 0),
      (5, 3, 0, 0),
      (5, 2_477, 0, 2_474),
      (249, u32::MAX, 0, u32::MAX - 125),
      (40, 0, 40, 0),
      (0, 9, 0, 9),
    ];
    for (damage, points, after, left) in cases {
      let mut stack = r676_pickaxe(damage);
      let what = format!("{points} points on {damage}");
      assert_eq!(stack.mend(points), left, "{what}: the rest");
      assert_eq!(stack.damage, after, "{what}: the damage");
    }
  }

  #[test]
  fn r676_only_a_damaged_item_with_mending_wants_it() {
    let c = content();
    assert!(r676_pickaxe(1).wants_mending());
    assert!(!r676_pickaxe(0).wants_mending(), "it is whole");
    let mut plain = r676_pickaxe(60);
    plain.enchants = vec![(Enchantment::Unbreaking, 3)];
    assert!(!plain.wants_mending(), "it has no Mending");
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c)
      .with_enchants(vec![(Enchantment::Mending, 1)], c);
    assert!(!book.wants_mending(), "it only stores it");
  }

  #[test]
  fn r547_the_new_effects_have_their_own_disk_codes() {
    let mut seen = Vec::new();
    for e in StatusEffect::ALL {
      let code = effect_code(e);
      assert!(!seen.contains(&code), "{e:?} repeats a code");
      assert_eq!(effect_from_code(code), Some(e));
      seen.push(code);
    }
    assert_eq!(effect_code(StatusEffect::InstantDamage), 15, "unchanged");
    assert_eq!(effect_code(StatusEffect::WaterBreathing), 16);
    assert_eq!(effect_code(StatusEffect::Infested), 22);
    // R575 adds one at the end, R596 three, and R678 one.
    assert_eq!(effect_code(StatusEffect::HeroOfTheVillage), 23);
    assert_eq!(effect_code(StatusEffect::Saturation), 24);
    assert_eq!(effect_code(StatusEffect::Blindness), 25);
    assert_eq!(effect_code(StatusEffect::Wither), 26);
    assert_eq!(effect_code(StatusEffect::Haste), 27);
  }

  #[test]
  fn r547_a_potion_stack_gives_its_colour_and_effects() {
    let c = content();
    let healing = PotionType::new(PotionBase::Healing, PotionTier::Normal);
    let bottle = ItemStack::of(ItemKind::Potion, 1, c)
      .with_potion(healing, c);
    let want = StatusEffect::InstantHealth.color();
    assert_eq!(bottle.potion_color(), Some(want));
    assert_eq!(bottle.potion_effects().len(), 1);
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert_eq!(stick.potion_color(), None);
    assert!(stick.potion_effects().is_empty());
  }
}
