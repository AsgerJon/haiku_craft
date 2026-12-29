//! Equipment: what a creature carries and wears (R527; four-creatures
//! spec 5.2, 6.1, 8.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, Content, DamageType, DecodeContext, ItemKind,
  MobKind, ToolKind, ToolMaterial,
};
use haiku_core::{BinReader, BinWriter, CodecError, Rng};
use haiku_items::{enchant_at, EquipmentSlot, ItemStack};
use haiku_world::Difficulty;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The slots a creature has, in save order (R527). The off-hand is not
/// among them: the spec gives creatures one hand.
const SLOTS: [EquipmentSlot; 5] = [
  EquipmentSlot::Mainhand,
  EquipmentSlot::Head,
  EquipmentSlot::Chest,
  EquipmentSlot::Legs,
  EquipmentSlot::Feet,
];

/// Chance that an armed creature holds its weapon in the left hand, 1 in
/// 20 (four-creatures spec 5.2, 6.1, 8.1).
const LEFT_HANDED_CHANCE: f64 = 0.05;

/// Chance that a zombie carries a weapon on Easy and Normal (spec 5.2).
const WEAPON_CHANCE: f64 = 0.01;

/// Chance that a zombie carries a weapon on Hard (spec 5.2).
const HARD_WEAPON_CHANCE: f64 = 0.05;

/// A carried weapon is an iron sword 1 time in this many, and otherwise
/// an iron shovel (spec 5.2: 1 in 3 and 2 in 3).
const SWORD_ONE_IN: u32 = 3;

/// Chance that a zombie wears armour on Normal. APPROX: the spec gives
/// 0 to 15 percent that grows with regional difficulty, which this game
/// does not have, so the middle of the range, 7.5 percent, is ours.
const NORMAL_ARMOR_CHANCE: f64 = 0.075;

/// Chance that a zombie wears armour on Hard. APPROX: the spec gives
/// 1.875 to 15 percent by regional difficulty, which this game does not
/// have, so the middle of the range, 8.4375 percent, is ours.
const HARD_ARMOR_CHANCE: f64 = 0.084375;

/// Chance that the bow of a skeleton is enchanted on Normal. APPROX: the bow
/// document gives 0 to 25 percent that grows with the danger level of the
/// region (9), which this game does not have, so the middle of the range is
/// taken, as for the armour of a zombie.
const NORMAL_BOW_CHANCE: f64 = 0.125;

/// Chance that the bow of a skeleton is enchanted on Hard. APPROX: the bow
/// document gives 3 to 25 percent, of which this is the middle.
const HARD_BOW_CHANCE: f64 = 0.14;

/// The least and the most power with which such a bow is enchanted, as an
/// enchanting table of that power would do it. APPROX, our own: the bow
/// document gives none. Flame needs 20 of it, so every enchantment that the
/// table has for a bow comes up, and the high ones seldom.
const BOW_POWER: (i32, i32) = (5, 25);

/// The shares, in percent, of the helmet materials, after leather (spec
/// 5.2): copper 32.2, gold 33.3, chain 9.7, iron 1.1, diamond 0.04.
const OTHER_SHARES: [(ArmorMaterial, f64); 5] = [
  (ArmorMaterial::Copper, 32.2),
  (ArmorMaterial::Golden, 33.3),
  (ArmorMaterial::Chainmail, 9.7),
  (ArmorMaterial::Iron, 1.1),
  (ArmorMaterial::Diamond, 0.04),
];

/// The whole of the shares, in percent.
const SHARE_TOTAL: f64 = 100.0;

/// The most points of enchantment protection that count (L4682).
const PROTECTION_CAP: f32 = 20.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What one creature carries and wears: a main hand, a head, a chest, a
/// legs and a feet slot, each an optional single item, and whether the
/// main hand is the left one (R527).
///
/// Only the zombie, the skeleton, the wither skeleton and the zombie
/// villager carry things (`Equipment::can_carry`). A renderer reads it
/// through `get` and
/// `left_handed`, and a summoner sets it through `Mob::equip`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Equipment {
  /// The items, indexed as `SLOTS`. Boxed, so that a `Mob` stays small
  /// enough for `EntityKind` (clippy `large_enum_variant`).
  slots: Box<[Option<ItemStack>; 5]>,
  /// Whether the weapon is held in the left hand.
  left_handed: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Equipment {
  /// Nothing carried, right-handed.
  pub fn empty() -> Equipment {
    Equipment::default()
  }

  /// Whether a creature of `kind` may carry and wear things (R527). A
  /// zombie villager can too, since its things drop when it is cured
  /// (villager document, 13.5; R576), but it comes with none (APPROX: no
  /// document gives the chances).
  pub fn can_carry(kind: MobKind) -> bool {
    matches!(
      kind,
      MobKind::Zombie
        | MobKind::Skeleton
        | MobKind::WitherSkeleton
        | MobKind::ZombieVillager
    )
  }

  /// The gear a creature of `kind` has at creation whatever the
  /// difficulty (R527): a skeleton a bow (spec 6.1), a wither skeleton a
  /// stone sword (spec 8.1), others nothing. An armed creature holds it
  /// in the left hand with chance 1 in 20.
  ///
  /// The zombie's weapon and armour depend on the difficulty and come
  /// from `Equipment::rolled_zombie`.
  pub fn fixed_for(
    kind: MobKind,
    c: &Content,
    rng: &mut Rng,
  ) -> Equipment {
    let mut gear = Equipment::fixed_right_handed(kind, c);
    gear.roll_hand(rng);
    gear
  }

  /// The gear of `fixed_for` in the right hand, with no roll. A record
  /// saved before R527 holds no gear, and a skeleton or wither skeleton
  /// in it gets this, so that an old world keeps its archers and
  /// swordsmen (R527).
  pub fn fixed_right_handed(kind: MobKind, c: &Content) -> Equipment {
    let mut gear = Equipment::empty();
    let weapon = match kind {
      MobKind::Skeleton => ItemKind::Bow,
      MobKind::WitherSkeleton => {
        ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone)
      }
      _ => return gear,
    };
    gear.slots[0] = Some(ItemStack::of(weapon, 1, c));
    gear
  }

  /// The gear a zombie gets at creation on `difficulty` (spec 5.2).
  ///
  /// A weapon with chance 1 percent on Easy and Normal and 5 percent on
  /// Hard, an iron sword 1 time in 3 and an iron shovel 2 times in 3.
  /// Armour with the chances of `NORMAL_ARMOR_CHANCE` and
  /// `HARD_ARMOR_CHANCE`, none on Easy: always a helmet, and no other
  /// piece. APPROX: the spec does not say which further pieces come with
  /// the helmet, so none do. APPROX: Peaceful has no zombies, and the
  /// spec gives it no chances, so it takes those of Easy. The left hand
  /// is rolled for an armed zombie.
  pub fn rolled_zombie(
    difficulty: Difficulty,
    c: &Content,
    rng: &mut Rng,
  ) -> Equipment {
    let (weapon, armor) = match difficulty {
      Difficulty::Peaceful | Difficulty::Easy => (WEAPON_CHANCE, 0.0),
      Difficulty::Normal => (WEAPON_CHANCE, NORMAL_ARMOR_CHANCE),
      Difficulty::Hard => (HARD_WEAPON_CHANCE, HARD_ARMOR_CHANCE),
    };
    let mut gear = Equipment::empty();
    if rng.chance(weapon) {
      let held = if rng.below(SWORD_ONE_IN) == 0 {
        ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron)
      } else {
        ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron)
      };
      gear.slots[0] = Some(ItemStack::of(held, 1, c));
    }
    if armor > 0.0 && rng.chance(armor) {
      let material = helmet_material(rng);
      let helmet = ItemKind::Armor(ArmorPiece::Helmet, material);
      gear.slots[1] = Some(ItemStack::of(helmet, 1, c));
    }
    gear.roll_hand(rng);
    gear
  }

  /// Enchants the bow in the hand of a skeleton that has just come into
  /// being, with the chance of `difficulty` (bow document, 9; R691): never
  /// on Easy. The enchantments are those of the enchanting table. APPROX:
  /// Peaceful has no skeletons, and takes the rule of Easy.
  ///
  /// One without a bow gets nothing.
  pub(crate) fn roll_bow(
    &mut self,
    difficulty: Difficulty,
    c: &Content,
    rng: &mut Rng,
  ) {
    let chance = match difficulty {
      Difficulty::Peaceful | Difficulty::Easy => return,
      Difficulty::Normal => NORMAL_BOW_CHANCE,
      Difficulty::Hard => HARD_BOW_CHANCE,
    };
    if !self.has_bow(c) || !rng.chance(chance) {
      return;
    }
    let power = rng.range_i32(BOW_POWER.0, BOW_POWER.1);
    let power = u32::try_from(power).expect("a power is not negative");
    let enchants = enchant_at(ItemKind::Bow, power, rng);
    let bow = self.slots[0].take().expect("it holds a bow");
    self.slots[0] = Some(bow.with_enchants(enchants, c));
  }

  /// The item `piece` of a creature as it drops: with its enchantments, and
  /// a bow worn by a random amount (bow document, 10; R691). APPROX, our
  /// own: every state from what it has to the last shot is equally likely.
  pub(crate) fn as_dropped(
    piece: &ItemStack,
    c: &Content,
    rng: &mut Rng,
  ) -> ItemStack {
    let mut stack = piece.clone();
    let def = stack.def(c);
    if def.kind == ItemKind::Bow {
      let least = i32::from(stack.damage);
      let most = (i32::from(def.max_damage) - 1).max(least);
      stack.damage = u16::try_from(rng.range_i32(least, most))
        .expect("the wear of a bow is below its durability");
    }
    stack
  }

  /// The item in `slot`, if any.
  ///
  /// # Panics
  ///
  /// For the off-hand, which a creature does not have.
  pub fn get(&self, slot: EquipmentSlot) -> Option<&ItemStack> {
    self.slots[index(slot)].as_ref()
  }

  /// Puts `stack` into `slot` and returns what was there. The head
  /// takes only a helmet, the chest a chestplate, and so on, and every
  /// stack is a single item.
  ///
  /// # Panics
  ///
  /// For the off-hand, for an item that does not fit the slot, and for a
  /// stack of more than one.
  pub fn set(
    &mut self,
    slot: EquipmentSlot,
    stack: Option<ItemStack>,
    c: &Content,
  ) -> Option<ItemStack> {
    if let Some(stack) = &stack {
      if let Err(why) = check_fit(slot, stack, c) {
        panic!("{} does not go in {slot:?}: {why}", stack.def(c).name);
      }
    }
    std::mem::replace(&mut self.slots[index(slot)], stack)
  }

  /// Whether the main hand is the left one (spec 5.2, 6.1, 8.1).
  pub fn left_handed(&self) -> bool {
    self.left_handed
  }

  /// Sets whether the main hand is the left one.
  pub fn set_left_handed(&mut self, left: bool) {
    self.left_handed = left;
  }

  /// Whether nothing is carried or worn.
  pub fn is_empty(&self) -> bool {
    self.slots.iter().all(Option::is_none)
  }

  /// Every carried or worn item, main hand first.
  pub fn pieces(&self) -> impl Iterator<Item = &ItemStack> {
    self.slots.iter().flatten()
  }

  /// Whether the main hand holds a bow (spec 6.3).
  pub fn has_bow(&self, c: &Content) -> bool {
    self
      .get(EquipmentSlot::Mainhand)
      .is_some_and(|stack| stack.def(c).kind == ItemKind::Bow)
  }

  /// The attack damage the main-hand item adds to a blow: the item's
  /// `attack_damage`, which already contains the bonus of its material
  /// (the spec's added damage, 5 for an iron sword). Nothing, or an
  /// item that is not a tool, adds 0 (R527; spec 5.3).
  pub fn weapon_figure(&self, c: &Content) -> f32 {
    self
      .get(EquipmentSlot::Mainhand)
      .map_or(0.0, |stack| figure_of(stack.def(c).kind, c))
  }

  /// Whether a blow with the main-hand item puts the raised shield of the
  /// player out of use, as an axe does (L2546; R650). The zombies of the
  /// fourth and the fifth level of a stronghold carry one (R670), and
  /// `Mob::equip` can give one to others.
  pub fn disables_shield(&self, c: &Content) -> bool {
    self
      .get(EquipmentSlot::Mainhand)
      .and_then(|stack| stack.def(c).tool)
      .is_some_and(|tool| tool.kind.disables_shield())
  }

  /// The armour points and the toughness the worn pieces add (spec
  /// 6.5.2, 6.5.3), each piece counting only in its own slot.
  pub fn armor_totals(&self, c: &Content) -> (f32, f32) {
    let mut armor = 0.0_f32;
    let mut toughness = 0.0_f32;
    for slot in &SLOTS[1..] {
      let Some(stack) = self.get(*slot) else {
        continue;
      };
      let Some((piece, material)) = stack.def(c).armor else {
        continue;
      };
      armor += f32::from(material.defense(piece));
      toughness += material.toughness();
    }
    (armor, toughness)
  }

  /// The knockback resistance the worn pieces add (spec 10.4.1; R546),
  /// each piece counting only in its own slot. The sum is 0 for a
  /// creature that wears nothing.
  pub fn knockback_resistance(&self, c: &Content) -> f64 {
    let mut total = 0.0_f64;
    for slot in &SLOTS[1..] {
      let Some(stack) = self.get(*slot) else {
        continue;
      };
      let Some((_, material)) = stack.def(c).armor else {
        continue;
      };
      total += f64::from(material.knockback_resistance());
    }
    total
  }

  /// The points of enchantment protection that the worn pieces give against
  /// `kind`, 20 at the most, as for the player (`ArmorStats::protection`,
  /// L4682; R670). A piece lies in no slot but its own (`set`).
  pub fn protection(&self, kind: DamageType) -> f32 {
    let mut points = 0.0_f32;
    for slot in &SLOTS[1..] {
      let Some(stack) = self.get(*slot) else {
        continue;
      };
      for &(e, level) in &stack.enchants {
        points += e.protection_points(level, kind);
      }
    }
    points.min(PROTECTION_CAP)
  }

  /// Writes the hand flag and the five slots (R527).
  ///
  /// # Panics
  ///
  /// When a held item is not registered, as `ItemStack::encode_slot`.
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    w.bool(self.left_handed);
    for slot in &self.slots {
      ItemStack::encode_slot(slot, w, c);
    }
  }

  /// Reads what `encode` wrote for a creature of `kind`.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, a bad slot, a creature that may
  /// not carry things, an item that does not fit its slot, or a stack of
  /// more than one.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
    kind: Option<MobKind>,
  ) -> Result<Equipment, CodecError> {
    let left_handed = r.bool()?;
    let mut gear = Equipment {
      left_handed,
      ..Equipment::empty()
    };
    for (i, slot) in SLOTS.iter().enumerate() {
      let stack = ItemStack::decode_slot(r, ctx)?;
      if let Some(stack) = &stack {
        if check_fit(*slot, stack, ctx.content).is_err() {
          return Err(CodecError::InvalidValue {
            what: "creature item that does not fit its slot",
            value: i as u64,
          });
        }
      }
      gear.slots[i] = stack;
    }
    if let Some(kind) = kind {
      if !gear.is_empty() && !Equipment::can_carry(kind) {
        return Err(CodecError::InvalidValue {
          what: "equipment on a creature that carries nothing",
          value: 0,
        });
      }
    }
    Ok(gear)
  }

  /// Rolls the hand of a creature that holds a weapon (1 in 20 left).
  /// An unarmed creature draws nothing.
  fn roll_hand(&mut self, rng: &mut Rng) {
    if self.slots[0].is_some() {
      self.left_handed = rng.chance(LEFT_HANDED_CHANCE);
    }
  }

  /// The attack damage that `kind` adds, the same figure `weapon_figure`
  /// gives for the main hand (R527).
  pub fn figure_of_kind(kind: ItemKind, c: &Content) -> f32 {
    figure_of(kind, c)
  }
}

/// The index of `slot` in `SLOTS`.
///
/// # Panics
///
/// For the off-hand, which a creature does not have.
fn index(slot: EquipmentSlot) -> usize {
  SLOTS
    .iter()
    .position(|s| *s == slot)
    .unwrap_or_else(|| panic!("a creature has no {slot:?} slot"))
}

/// The attack figure of the tool `kind`: its `attack_damage`, which
/// already contains the bonus of its material (spec 5.3 and 6.3.2, the
/// added damage). 0 for any item that is not a tool.
fn figure_of(kind: ItemKind, c: &Content) -> f32 {
  c.items
    .def(c.items.id(kind))
    .tool
    .map_or(0.0, |tool| tool.attack_damage)
}

/// Whether `stack` may go in `slot` of a creature: a single item, and
/// in an armour slot the piece of that slot.
fn check_fit(
  slot: EquipmentSlot,
  stack: &ItemStack,
  c: &Content,
) -> Result<(), &'static str> {
  if stack.count != 1 {
    return Err("a creature holds a single item per slot");
  }
  let want = match slot {
    EquipmentSlot::Mainhand => return Ok(()),
    EquipmentSlot::Head => ArmorPiece::Helmet,
    EquipmentSlot::Chest => ArmorPiece::Chestplate,
    EquipmentSlot::Legs => ArmorPiece::Leggings,
    EquipmentSlot::Feet => ArmorPiece::Boots,
    EquipmentSlot::Offhand => return Err("a creature has no off-hand"),
  };
  match stack.def(c).armor {
    Some((piece, _)) if piece == want => Ok(()),
    _ => Err("the slot takes only its own armour piece"),
  }
}

/// A helmet material by the shares of spec 5.2. APPROX: the listed shares
/// sum to 99.94, and the remainder goes to leather, which is 23.66.
fn helmet_material(rng: &mut Rng) -> ArmorMaterial {
  let others: f64 = OTHER_SHARES.iter().map(|(_, share)| share).sum();
  let mut x = rng.next_f64() * SHARE_TOTAL;
  let leather = SHARE_TOTAL - others;
  if x < leather {
    return ArmorMaterial::Leather;
  }
  x -= leather;
  for (material, share) in &OTHER_SHARES[..OTHER_SHARES.len() - 1] {
    if x < *share {
      return *material;
    }
    x -= share;
  }
  OTHER_SHARES[OTHER_SHARES.len() - 1].0
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// How many of `n` zombie rolls on `difficulty` satisfy `pick`.
  fn count_of(
    difficulty: Difficulty,
    n: u64,
    pick: impl Fn(&Equipment) -> bool,
  ) -> u64 {
    let c = Content::get();
    let mut rng = Rng::new(527);
    (0..n)
      .filter(|_| pick(&Equipment::rolled_zombie(difficulty, c, &mut rng)))
      .count() as u64
  }

  /// Whether `got` of `n` lies within `tol` standard deviations of the
  /// share `p`.
  fn near(got: u64, n: u64, p: f64, tol: f64) -> bool {
    let mean = n as f64 * p;
    let sigma = (n as f64 * p * (1.0 - p)).sqrt();
    (got as f64 - mean).abs() <= tol * sigma
  }

  fn weapon(gear: &Equipment) -> bool {
    gear.get(EquipmentSlot::Mainhand).is_some()
  }

  fn helmet(gear: &Equipment) -> bool {
    gear.get(EquipmentSlot::Head).is_some()
  }

  #[test]
  fn r527_the_zombie_weapon_chance_is_1_1_and_5_percent() {
    let n = 200_000;
    for (difficulty, p) in [
      (Difficulty::Easy, 0.01),
      (Difficulty::Normal, 0.01),
      (Difficulty::Hard, 0.05),
    ] {
      let got = count_of(difficulty, n, weapon);
      assert!(near(got, n, p, 4.0), "{difficulty:?}: {got} of {n}");
    }
  }

  #[test]
  fn r527_a_weapon_is_an_iron_sword_once_in_three_else_a_shovel() {
    let c = Content::get();
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let shovel = ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron);
    let mut rng = Rng::new(11);
    let (mut swords, mut shovels) = (0_u64, 0_u64);
    for _ in 0..200_000 {
      let gear = Equipment::rolled_zombie(Difficulty::Hard, c, &mut rng);
      match gear.get(EquipmentSlot::Mainhand).map(|s| s.def(c).kind) {
        Some(k) if k == sword => swords += 1,
        Some(k) if k == shovel => shovels += 1,
        Some(other) => panic!("a zombie weapon is {other:?}"),
        None => {}
      }
    }
    let armed = swords + shovels;
    assert!(armed > 5_000, "{armed} armed zombies");
    assert!(near(swords, armed, 1.0 / 3.0, 4.0), "{swords} of {armed}");
  }

  #[test]
  fn r527_the_zombie_armour_chance_is_0_7_5_and_8_4375_percent() {
    let n = 200_000;
    assert_eq!(count_of(Difficulty::Easy, n, helmet), 0, "none on Easy");
    for (difficulty, p) in
      [(Difficulty::Normal, 0.075), (Difficulty::Hard, 0.084375)]
    {
      let got = count_of(difficulty, n, helmet);
      assert!(near(got, n, p, 4.0), "{difficulty:?}: {got} of {n}");
    }
  }

  #[test]
  fn r527_armour_is_a_helmet_alone() {
    let c = Content::get();
    let mut rng = Rng::new(3);
    for _ in 0..50_000 {
      let gear = Equipment::rolled_zombie(Difficulty::Hard, c, &mut rng);
      for slot in [
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
      ] {
        assert!(gear.get(slot).is_none(), "{slot:?} stays bare");
      }
    }
  }

  #[test]
  fn r527_helmet_materials_follow_the_shares_of_spec_5_2() {
    let n = 400_000_u64;
    let mut rng = Rng::new(5);
    let mut seen = std::collections::HashMap::new();
    for _ in 0..n {
      *seen.entry(helmet_material(&mut rng)).or_insert(0_u64) += 1;
    }
    let want = [
      (ArmorMaterial::Leather, 0.2366),
      (ArmorMaterial::Copper, 0.322),
      (ArmorMaterial::Golden, 0.333),
      (ArmorMaterial::Chainmail, 0.097),
      (ArmorMaterial::Iron, 0.011),
      (ArmorMaterial::Diamond, 0.0004),
    ];
    for (material, p) in want {
      let got = seen.get(&material).copied().unwrap_or(0);
      assert!(near(got, n, p, 5.0), "{material:?}: {got} of {n}");
    }
    assert_eq!(seen.len(), 6, "no other material: {seen:?}");
  }

  #[test]
  fn r527_the_shares_and_the_leather_remainder_sum_to_100() {
    let others: f64 = OTHER_SHARES.iter().map(|(_, s)| s).sum();
    assert!((others - 76.34).abs() < 1e-9, "the listed shares");
    assert!((SHARE_TOTAL - others - 23.66).abs() < 1e-9, "the leather");
  }

  #[test]
  fn r527_one_armed_creature_in_twenty_is_left_handed() {
    let c = Content::get();
    let n = 100_000;
    for kind in [MobKind::Skeleton, MobKind::WitherSkeleton] {
      let mut rng = Rng::new(21);
      let left = (0..n)
        .filter(|_| Equipment::fixed_for(kind, c, &mut rng).left_handed())
        .count() as u64;
      assert!(near(left, n, 0.05, 4.0), "{kind:?}: {left} of {n}");
    }
    // An armed zombie rolls its hand the same way, an unarmed one never
    // holds a weapon in either.
    let mut rng = Rng::new(22);
    let (mut armed, mut left) = (0_u64, 0_u64);
    for _ in 0..400_000 {
      let gear = Equipment::rolled_zombie(Difficulty::Hard, c, &mut rng);
      if weapon(&gear) {
        armed += 1;
        left += u64::from(gear.left_handed());
      } else {
        assert!(!gear.left_handed(), "no weapon, no hand");
      }
    }
    assert!(near(left, armed, 0.05, 4.0), "{left} of {armed}");
  }

  #[test]
  fn r527_a_skeleton_gets_a_bow_and_a_wither_skeleton_a_stone_sword() {
    let c = Content::get();
    let mut rng = Rng::new(1);
    let skeleton = Equipment::fixed_for(MobKind::Skeleton, c, &mut rng);
    assert!(skeleton.has_bow(c));
    let wither = Equipment::fixed_for(MobKind::WitherSkeleton, c, &mut rng);
    let stone = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone);
    let held = wither.get(EquipmentSlot::Mainhand).expect("a sword");
    assert_eq!(held.def(c).kind, stone);
    assert!(Equipment::fixed_for(MobKind::Creeper, c, &mut rng).is_empty());
  }

  #[test]
  fn r691_a_bow_comes_enchanted_by_the_chance_of_the_difficulty() {
    use haiku_content::Enchantment;
    let c = Content::get();
    let n = 20_000_u64;
    for (difficulty, p) in [
      (Difficulty::Easy, 0.0),
      (Difficulty::Normal, 0.125),
      (Difficulty::Hard, 0.14),
    ] {
      let mut rng = Rng::new(691);
      let mut found = std::collections::HashSet::new();
      let mut enchanted = 0_u64;
      for _ in 0..n {
        let mut gear = Equipment::fixed_right_handed(MobKind::Skeleton, c);
        gear.roll_bow(difficulty, c, &mut rng);
        let bow = gear.get(EquipmentSlot::Mainhand).expect("a bow");
        enchanted += u64::from(!bow.enchants.is_empty());
        found.extend(bow.enchants.iter().map(|&(e, _)| e));
      }
      let close = near(enchanted, n, p, 4.0);
      assert!(close, "{difficulty:?}: {enchanted} of {n}");
      for e in [Enchantment::Power, Enchantment::Punch, Enchantment::Flame]
      {
        assert_eq!(found.contains(&e), p > 0.0, "{difficulty:?}: {e:?}");
      }
    }
    // One without a bow gets none.
    let mut bare = Equipment::empty();
    bare.roll_bow(Difficulty::Hard, c, &mut Rng::new(1));
    assert!(bare.is_empty());
  }

  #[test]
  fn r691_a_bow_drops_worn_by_chance_and_keeps_its_enchantments() {
    use haiku_content::Enchantment;
    let c = Content::get();
    let mut rng = Rng::new(692);
    let level = vec![(Enchantment::Power, 2)];
    let bow = ItemStack::of(ItemKind::Bow, 1, c).with_enchants(level, c);
    let most = i32::from(bow.def(c).max_damage);
    let mut wears = Vec::new();
    for _ in 0..2_000 {
      let dropped = Equipment::as_dropped(&bow, c, &mut rng);
      assert_eq!(dropped.level_of(Enchantment::Power), 2);
      wears.push(i32::from(dropped.damage));
    }
    let low = wears.iter().copied().min().expect("some");
    let high = wears.iter().copied().max().expect("some");
    assert!((0..=5).contains(&low), "{low} is almost whole");
    assert!((most - 6..most).contains(&high), "{high} still shoots");
    // Another weapon keeps the wear that it has.
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone);
    let sword = ItemStack::of(sword, 1, c);
    assert_eq!(Equipment::as_dropped(&sword, c, &mut rng), sword);
  }

  #[test]
  fn r527_the_weapon_figure_is_the_added_damage_of_the_item() {
    let c = Content::get();
    let mut gear = Equipment::empty();
    assert_eq!(gear.weapon_figure(c), 0.0);
    let iron = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    gear.set(EquipmentSlot::Mainhand, Some(ItemStack::of(iron, 1, c)), c);
    assert_eq!(gear.weapon_figure(c), 5.0, "the added damage of iron");
    let bow = ItemStack::of(ItemKind::Bow, 1, c);
    gear.set(EquipmentSlot::Mainhand, Some(bow), c);
    assert_eq!(gear.weapon_figure(c), 0.0, "a bow adds nothing by hand");
  }

  #[test]
  fn r527_worn_armour_adds_its_points_and_toughness() {
    let c = Content::get();
    let mut gear = Equipment::empty();
    assert_eq!(gear.armor_totals(c), (0.0, 0.0));
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond);
    gear.set(EquipmentSlot::Head, Some(ItemStack::of(kind, 1, c)), c);
    let (armor, toughness) = gear.armor_totals(c);
    assert_eq!(armor, 3.0);
    assert_eq!(toughness, ArmorMaterial::Diamond.toughness());
  }

  #[test]
  fn r670_the_protection_of_worn_pieces_is_summed_and_not_of_a_weapon() {
    use haiku_content::Enchantment;
    let c = Content::get();
    let mut gear = Equipment::empty();
    assert_eq!(gear.protection(DamageType::PlayerAttack), 0.0);
    let one = |kind: ItemKind| {
      let level = vec![(Enchantment::Protection, 1)];
      Some(ItemStack::of(kind, 1, c).with_enchants(level, c))
    };
    let mail = ArmorMaterial::Netherite;
    for (slot, piece) in [
      (EquipmentSlot::Head, ArmorPiece::Helmet),
      (EquipmentSlot::Chest, ArmorPiece::Chestplate),
      (EquipmentSlot::Legs, ArmorPiece::Leggings),
      (EquipmentSlot::Feet, ArmorPiece::Boots),
    ] {
      gear.set(slot, one(ItemKind::Armor(piece, mail)), c);
    }
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Netherite);
    gear.set(EquipmentSlot::Mainhand, Some(ItemStack::of(axe, 1, c)), c);
    // [L4817]: a point a level on each piece.
    assert_eq!(gear.protection(DamageType::PlayerAttack), 4.0);
  }

  #[test]
  #[should_panic(expected = "does not go in")]
  fn r527_a_chestplate_does_not_go_on_the_head() {
    let c = Content::get();
    let kind = ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    Equipment::empty().set(
      EquipmentSlot::Head,
      Some(ItemStack::of(kind, 1, c)),
      c,
    );
  }

  #[test]
  #[should_panic(expected = "no Offhand slot")]
  fn r527_a_creature_has_no_off_hand() {
    Equipment::empty().get(EquipmentSlot::Offhand);
  }

  #[test]
  fn r527_equipment_round_trips_through_its_record() {
    let c = Content::get();
    let mut gear = Equipment::empty();
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let mut held = ItemStack::of(sword, 1, c);
    held.damage = 17;
    gear.set(EquipmentSlot::Mainhand, Some(held), c);
    let cap = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden);
    gear.set(EquipmentSlot::Head, Some(ItemStack::of(cap, 1, c)), c);
    gear.set_left_handed(true);
    let mut w = BinWriter::new();
    gear.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    let back = Equipment::decode(&mut r, &mut ctx, Some(MobKind::Zombie))
      .expect("decodes");
    r.finish().expect("read in full");
    assert_eq!(back, gear);
    let mut r = BinReader::new(&bytes);
    let creeper = Some(MobKind::Creeper);
    let refused = Equipment::decode(&mut r, &mut ctx, creeper);
    assert!(refused.is_err(), "a creeper carries nothing");
  }
}
