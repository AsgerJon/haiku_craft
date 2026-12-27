//! SmithState: the smithing table's template, base, and addition slots,
//! and the netherite upgrade and the armour trims they give (Spec 7.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorTrim, Content, ItemKind, ToolKind, ToolMaterial,
  TrimMaterial, TrimPattern,
};

use crate::{ItemStack, SlotRef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The smithing table's three input slots (Spec 7.5, L5528). They give
/// the netherite upgrade (L2947; R401) or an armour trim (L2948; R566).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmithState {
  template: Option<ItemStack>,
  base: Option<ItemStack>,
  addition: Option<ItemStack>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SmithState {
  /// The stack in input slot `s`, or `None` when it is empty.
  ///
  /// # Panics
  ///
  /// When `s` is not one of the three inputs.
  pub fn slot(&self, s: SlotRef) -> Option<&ItemStack> {
    match s {
      SlotRef::SmithTemplate => self.template.as_ref(),
      SlotRef::SmithBase => self.base.as_ref(),
      SlotRef::SmithAddition => self.addition.as_ref(),
      other => panic!("{other:?} is not a smithing input"),
    }
  }

  /// The input slot `s`, for writing.
  ///
  /// # Panics
  ///
  /// When `s` is not one of the three inputs.
  pub(crate) fn slot_mut(&mut self, s: SlotRef) -> &mut Option<ItemStack> {
    match s {
      SlotRef::SmithTemplate => &mut self.template,
      SlotRef::SmithBase => &mut self.base,
      SlotRef::SmithAddition => &mut self.addition,
      other => panic!("{other:?} is not a smithing input"),
    }
  }

  /// APPROX: the upgrade costs no levels and keeps the name, as the spec
  /// names neither (R401).
  ///
  /// The upgrade the inputs give (Spec 7.5, L2947): a Netherite Upgrade
  /// Smithing Template, a diamond sword, pickaxe, axe, shovel, hoe,
  /// helmet, chestplate, leggings, or boots, and a Netherite Ingot give
  /// the netherite item, keeping the enchantments, the damage, and the
  /// name. Spear, horse armour and nautilus armour are not in the catalog
  /// (gaps, R401). Nothing is offered without all three inputs in place.
  ///
  /// A trim template instead gives the trim of `trim_result` (R566).
  pub fn result(&self, c: &Content) -> Option<ItemStack> {
    let template = self.template.as_ref()?;
    let base = self.base.as_ref()?;
    let addition = self.addition.as_ref()?;
    if let ItemKind::TrimTemplate(pattern) = template.def(c).kind {
      return trim_result(pattern, base, addition, c);
    }
    if template.def(c).kind != ItemKind::NetheriteUpgradeSmithingTemplate {
      return None;
    }
    if addition.def(c).kind != ItemKind::NetheriteIngot {
      return None;
    }
    // R535 (design 10.4): issued armour is never upgraded to the top
    // grade, and a worked issued tool or sword keeps the rule too.
    if base.is_issued_armour(c) {
      return None;
    }
    let netherite = netherite_of(base.def(c).kind)?;
    let mut out = base.clone();
    out.item = c.items.id(netherite);
    Some(out)
  }

  /// Consumes one upgrade or one trim: one template, the whole base, and
  /// one ingot or trim material (Spec 7.5, L2946; elytra spec, Armor
  /// trims, Cost). The result replaces the base. Every base that gives a
  /// result is a single item, as gear with durability stacks to 1
  /// (L2365), so the whole base is one item.
  pub(crate) fn consume(&mut self) {
    take_one(&mut self.template);
    self.base = None;
    take_one(&mut self.addition);
  }

  /// Empties the three inputs, for closing the menu.
  pub(crate) fn take_inputs(&mut self) -> Vec<ItemStack> {
    let mut out = Vec::new();
    out.extend(self.template.take());
    out.extend(self.base.take());
    out.extend(self.addition.take());
    out
  }
}

/// The netherite counterpart of a diamond item of `kind`, or `None` when
/// the netherite upgrade does not take it (Spec 7.5, L2947).
fn netherite_of(kind: ItemKind) -> Option<ItemKind> {
  match kind {
    ItemKind::Tool(tool, ToolMaterial::Diamond) => match tool {
      ToolKind::Pickaxe
      | ToolKind::Axe
      | ToolKind::Shovel
      | ToolKind::Hoe
      | ToolKind::Sword => {
        Some(ItemKind::Tool(tool, ToolMaterial::Netherite))
      }
    },
    ItemKind::Armor(piece, ArmorMaterial::Diamond) => {
      Some(ItemKind::Armor(piece, ArmorMaterial::Netherite))
    }
    _ => None,
  }
}

/// The trim the inputs give under a template of `pattern` (elytra spec,
/// "Armor trims"; Spec 7.5, L2948; R566): a base that takes a trim, which
/// is a helmet, chestplate, leggings or boots of any armour material or
/// the Elytra, and a trim material in the addition slot give one copy of
/// the base with that pattern and material. Every other property of the
/// base is kept: the damage, the enchantments, the name and the dye
/// colour. A trim the base already carries is replaced.
///
/// There is no result when the base already has exactly that trim, when
/// the addition is no trim material, when the base takes no trim, and for
/// issued armour, which cannot be worked (design 10.4; R535).
fn trim_result(
  pattern: TrimPattern,
  base: &ItemStack,
  addition: &ItemStack,
  c: &Content,
) -> Option<ItemStack> {
  let material = TrimMaterial::of_item(addition.def(c).kind)?;
  if !ArmorTrim::fits(base.def(c).kind) || base.is_issued_armour(c) {
    return None;
  }
  let trim = ArmorTrim { pattern, material };
  if base.trim == Some(trim) {
    return None;
  }
  let mut out = base.clone();
  out.count = 1;
  out.trim = Some(trim);
  Some(out)
}

/// Takes one item off an input slot, emptying it at the last.
fn take_one(slot: &mut Option<ItemStack>) {
  let Some(stack) = slot.as_mut() else {
    return;
  };
  if stack.count <= 1 {
    *slot = None;
  } else {
    stack.count -= 1;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Enchantment, ToolKind};

  fn content() -> &'static Content {
    Content::get()
  }

  fn diamond_pickaxe(c: &Content) -> ItemStack {
    let kind = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    ItemStack::of(kind, 1, c)
  }

  fn template(c: &Content) -> ItemStack {
    ItemStack::of(ItemKind::NetheriteUpgradeSmithingTemplate, 1, c)
  }

  fn ingot(c: &Content) -> ItemStack {
    ItemStack::of(ItemKind::NetheriteIngot, 1, c)
  }

  fn table(
    template: Option<ItemStack>,
    base: Option<ItemStack>,
    addition: Option<ItemStack>,
  ) -> SmithState {
    SmithState {
      template,
      base,
      addition,
    }
  }

  #[test]
  fn r401_the_netherite_upgrade_needs_its_template() {
    let c = content();
    let without = table(None, Some(diamond_pickaxe(c)), Some(ingot(c)));
    assert_eq!(without.result(c), None, "no template, no upgrade");
    let with = table(
      Some(template(c)),
      Some(diamond_pickaxe(c)),
      Some(ingot(c)),
    );
    let upgraded = with.result(c).expect("the template upgrades it");
    assert_eq!(
      upgraded.def(c).kind,
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Netherite)
    );
  }

  #[test]
  fn r401_the_upgrade_needs_the_netherite_ingot_and_diamond_gear() {
    let c = content();
    let wrong_addition = table(
      Some(template(c)),
      Some(diamond_pickaxe(c)),
      Some(ItemStack::of(ItemKind::IronIngot, 1, c)),
    );
    assert_eq!(wrong_addition.result(c), None);
    let iron = ItemStack::of(
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron),
      1,
      c,
    );
    let wrong_base =
      table(Some(template(c)), Some(iron), Some(ingot(c)));
    assert_eq!(wrong_base.result(c), None, "iron is not upgraded");
  }

  #[test]
  fn r401_the_upgrade_keeps_enchantments_and_damage() {
    let c = content();
    let mut base = diamond_pickaxe(c)
      .with_enchants(vec![(Enchantment::Efficiency, 3)], c);
    base.damage = 100;
    let state = table(Some(template(c)), Some(base), Some(ingot(c)));
    let upgraded = state.result(c).expect("upgraded");
    assert_eq!(upgraded.damage, 100, "the damage is kept (L2947)");
    assert_eq!(upgraded.level_of(Enchantment::Efficiency), 3);
  }

  #[test]
  fn r401_consuming_an_upgrade_takes_one_template_and_one_ingot() {
    let c = content();
    let mut state = table(
      Some(template(c)),
      Some(diamond_pickaxe(c)),
      Some(ingot(c)),
    );
    state.consume();
    assert_eq!(state.slot(SlotRef::SmithTemplate), None);
    assert_eq!(state.slot(SlotRef::SmithBase), None);
    assert_eq!(state.slot(SlotRef::SmithAddition), None);
  }

  #[test]
  fn r535_issued_diamond_armour_is_never_upgraded_to_the_top_grade() {
    use haiku_content::{ArmorMaterial, ArmorPiece};
    let c = content();
    let kind =
      ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Diamond);
    let free = ItemStack::of(kind, 1, c);
    let ok = table(Some(template(c)), Some(free.clone()), Some(ingot(c)));
    assert!(ok.result(c).is_some(), "a free piece is upgraded");
    let issued = free.with_issued();
    let no = table(Some(template(c)), Some(issued), Some(ingot(c)));
    assert_eq!(no.result(c), None);
  }

  /// One smithing template of `pattern`.
  fn trim_template(pattern: TrimPattern, c: &Content) -> ItemStack {
    ItemStack::of(ItemKind::TrimTemplate(pattern), 1, c)
  }

  /// One fresh armour piece of `material`.
  fn armour(
    piece: haiku_content::ArmorPiece,
    material: ArmorMaterial,
    c: &Content,
  ) -> ItemStack {
    ItemStack::of(ItemKind::Armor(piece, material), 1, c)
  }

  /// One fresh iron chestplate.
  fn iron_chestplate(c: &Content) -> ItemStack {
    armour(haiku_content::ArmorPiece::Chestplate, ArmorMaterial::Iron, c)
  }

  /// The trim of `pattern` in `material`.
  fn trim(pattern: TrimPattern, material: TrimMaterial) -> ArmorTrim {
    ArmorTrim { pattern, material }
  }

  /// The table with a template of `pattern`, `base`, and one item of
  /// `addition`.
  fn trim_table(
    pattern: TrimPattern,
    base: ItemStack,
    addition: ItemKind,
    c: &Content,
  ) -> SmithState {
    table(
      Some(trim_template(pattern, c)),
      Some(base),
      Some(ItemStack::of(addition, 1, c)),
    )
  }

  #[test]
  fn r566_a_template_a_base_and_a_material_give_one_trimmed_base() {
    let c = content();
    let state = trim_table(
      TrimPattern::Coast,
      iron_chestplate(c),
      ItemKind::GoldIngot,
      c,
    );
    let out = state.result(c).expect("the trim is offered");
    assert_eq!(out.trim, Some(trim(TrimPattern::Coast, TrimMaterial::Gold)));
    assert_eq!(out.item, iron_chestplate(c).item, "the same item");
    assert_eq!(out.count, 1, "a single copy");
  }

  #[test]
  fn r566_the_trim_keeps_every_other_property_of_the_base() {
    let c = content();
    let mut base = armour(
      haiku_content::ArmorPiece::Boots,
      ArmorMaterial::Leather,
      c,
    )
    .with_enchants(vec![(Enchantment::FeatherFalling, 2)], c)
    .with_dyed(haiku_core::Rgb::from_hex(0xAD5398), c);
    base.damage = 20;
    base.name = Some("Runners".to_string());
    base.prior_work = 1;
    let state =
      trim_table(TrimPattern::Wild, base.clone(), ItemKind::Emerald, c);
    let out = state.result(c).expect("the trim is offered");
    let mut want = base;
    want.trim = Some(trim(TrimPattern::Wild, TrimMaterial::Emerald));
    assert_eq!(out, want, "only the trim differs");
    assert_eq!(out.dyed, Some(haiku_core::Rgb::from_hex(0xAD5398)));
    assert_eq!(out.level_of(Enchantment::FeatherFalling), 2);
    assert_eq!(out.damage, 20);
  }

  #[test]
  fn r566_every_pattern_and_every_material_trims() {
    let c = content();
    let helmet = armour(
      haiku_content::ArmorPiece::Helmet,
      ArmorMaterial::Diamond,
      c,
    );
    for pattern in TrimPattern::ALL {
      for material in TrimMaterial::ALL {
        let state =
          trim_table(pattern, helmet.clone(), material.item(), c);
        let out = state.result(c).expect("the trim is offered");
        assert_eq!(out.trim, Some(trim(pattern, material)));
      }
    }
  }

  #[test]
  fn r566_every_armour_piece_and_the_elytra_are_a_base() {
    let c = content();
    for material in ArmorMaterial::ALL {
      for piece in haiku_content::ArmorPiece::ALL {
        if !material.has_piece(piece) {
          continue;
        }
        let base = armour(piece, material, c);
        let state =
          trim_table(TrimPattern::Rib, base, ItemKind::Redstone, c);
        assert!(state.result(c).is_some(), "{piece:?} of {material:?}");
      }
    }
    let mut wings = ItemStack::of(ItemKind::Elytra, 1, c)
      .with_dyed(haiku_core::Rgb::from_hex(0x3C44AA), c);
    wings.damage = 431;
    assert!(wings.is_worn_out(c), "wings at their last point");
    let state = trim_table(
      TrimPattern::Spire,
      wings.clone(),
      ItemKind::AmethystShard,
      c,
    );
    let out = state.result(c).expect("the Elytra takes a trim");
    assert_eq!(
      out.trim,
      Some(trim(TrimPattern::Spire, TrimMaterial::Amethyst))
    );
    assert_eq!((out.dyed, out.damage), (wings.dyed, 431));
  }

  #[test]
  fn r566_a_trim_needs_a_material_and_a_base_that_takes_one() {
    let c = content();
    let no_material = trim_table(
      TrimPattern::Coast,
      iron_chestplate(c),
      ItemKind::Stick,
      c,
    );
    assert_eq!(no_material.result(c), None, "a stick is no material");
    for base in [
      diamond_pickaxe(c),
      ItemStack::of(ItemKind::Stick, 1, c),
      ItemStack::of(ItemKind::Shield, 1, c),
      ItemStack::of(
        ItemKind::Head(haiku_content::HeadKind::Zombie),
        1,
        c,
      ),
    ] {
      let state =
        trim_table(TrimPattern::Coast, base, ItemKind::GoldIngot, c);
      assert_eq!(state.result(c), None, "no trim on this base");
    }
    let no_template =
      table(None, Some(iron_chestplate(c)), Some(ingot(c)));
    assert_eq!(no_template.result(c), None, "no template, no trim");
    let wrong_template = table(
      Some(template(c)),
      Some(iron_chestplate(c)),
      Some(ItemStack::of(ItemKind::GoldIngot, 1, c)),
    );
    assert_eq!(
      wrong_template.result(c),
      None,
      "the netherite template trims nothing"
    );
  }

  #[test]
  fn r566_the_same_trim_gives_no_result_and_another_replaces_it() {
    let c = content();
    let coast_gold = trim(TrimPattern::Coast, TrimMaterial::Gold);
    let trimmed = iron_chestplate(c).with_trim(coast_gold, c);
    let same = trim_table(
      TrimPattern::Coast,
      trimmed.clone(),
      ItemKind::GoldIngot,
      c,
    );
    assert_eq!(same.result(c), None, "exactly that trim already");
    let other_material = trim_table(
      TrimPattern::Coast,
      trimmed.clone(),
      ItemKind::IronIngot,
      c,
    );
    assert_eq!(
      other_material.result(c).expect("another material").trim,
      Some(trim(TrimPattern::Coast, TrimMaterial::Iron))
    );
    let other_pattern =
      trim_table(TrimPattern::Dune, trimmed, ItemKind::GoldIngot, c);
    assert_eq!(
      other_pattern.result(c).expect("another pattern").trim,
      Some(trim(TrimPattern::Dune, TrimMaterial::Gold))
    );
  }

  #[test]
  fn r566_issued_armour_takes_no_trim() {
    let c = content();
    let issued = iron_chestplate(c).with_issued();
    let state =
      trim_table(TrimPattern::Coast, issued, ItemKind::GoldIngot, c);
    assert_eq!(state.result(c), None, "issued armour cannot be worked");
  }

  #[test]
  fn r566_a_trim_uses_up_one_of_each_input() {
    let c = content();
    let coast = ItemKind::TrimTemplate(TrimPattern::Coast);
    let mut state = table(
      Some(ItemStack::of(coast, 3, c)),
      Some(iron_chestplate(c)),
      Some(ItemStack::of(ItemKind::GoldIngot, 5, c)),
    );
    assert!(state.result(c).is_some());
    state.consume();
    let left = |s: SlotRef| state.slot(s).map(|stack| stack.count);
    assert_eq!(left(SlotRef::SmithTemplate), Some(2), "one template");
    assert_eq!(left(SlotRef::SmithBase), None, "the base");
    assert_eq!(left(SlotRef::SmithAddition), Some(4), "one material");
    assert_eq!(state.result(c), None, "no base is left to trim");
  }

  #[test]
  fn r566_the_netherite_ingot_trims_under_a_trim_template() {
    let c = content();
    let chestplate = armour(
      haiku_content::ArmorPiece::Chestplate,
      ArmorMaterial::Diamond,
      c,
    );
    // Under a trim template the ingot is the Netherite trim material,
    // and the piece stays diamond.
    let state = trim_table(
      TrimPattern::Ward,
      chestplate.clone(),
      ItemKind::NetheriteIngot,
      c,
    );
    let out = state.result(c).expect("the trim is offered");
    assert_eq!(out.item, chestplate.item, "still diamond");
    let ward = trim(TrimPattern::Ward, TrimMaterial::Netherite);
    assert_eq!(out.trim, Some(ward));
    // The netherite upgrade keeps the trim, as it keeps the rest.
    let upgrade = table(Some(template(c)), Some(out), Some(ingot(c)));
    let upgraded = upgrade.result(c).expect("the upgrade is offered");
    assert_eq!(upgraded.trim, Some(ward), "the trim is kept");
    assert_eq!(
      upgraded.def(c).kind,
      ItemKind::Armor(
        haiku_content::ArmorPiece::Chestplate,
        ArmorMaterial::Netherite
      )
    );
  }
}
