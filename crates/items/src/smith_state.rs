//! SmithState: the smithing table's template, base, and addition slots,
//! and the netherite upgrade they give (Spec 7.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, Content, ItemKind, ToolKind, ToolMaterial,
};

use crate::{ItemStack, SlotRef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The smithing table's three input slots (Spec 7.5, L5528). The armour
/// trims of 7.5 (L2948) are not built: no trim template or trim material
/// is stored (R401).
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
  pub fn result(&self, c: &Content) -> Option<ItemStack> {
    let template = self.template.as_ref()?;
    let base = self.base.as_ref()?;
    let addition = self.addition.as_ref()?;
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

  /// Consumes one upgrade: one template, the whole base, and one ingot
  /// (Spec 7.5, L2946). The result replaces the base.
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
}
