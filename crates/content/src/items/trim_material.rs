//! TrimMaterial: the 11 armour trim materials (Spec 6.7.2; R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One armour trim material (elytra spec, Armor trims: "Materials | 11
/// items"; description 6.7.2, L2620; R566). One item supplies each
/// material, and the material gives the trim its colours.
///
/// The members stand in the order of the elytra spec, which is also the
/// order of `ALL`. The place of a member in `ALL` is its disk code, so a
/// new material goes at the end and no member ever moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrimMaterial {
  /// Amethyst, from the Amethyst Shard.
  Amethyst,
  /// Copper, from the Copper Ingot.
  Copper,
  /// Diamond, from the Diamond.
  Diamond,
  /// Emerald, from the Emerald.
  Emerald,
  /// Gold, from the Gold Ingot.
  Gold,
  /// Iron, from the Iron Ingot.
  Iron,
  /// Lapis, from Lapis Lazuli.
  Lapis,
  /// Netherite, from the Netherite Ingot.
  Netherite,
  /// Quartz, from the quartz item, which is Nether Quartz here (R255).
  Quartz,
  /// Redstone, from Redstone Dust.
  Redstone,
  /// Resin, from the Resin Brick.
  Resin,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TrimMaterial {
  /// Every material, in declaration order. The index is the disk code.
  pub const ALL: [TrimMaterial; 11] = [
    TrimMaterial::Amethyst,
    TrimMaterial::Copper,
    TrimMaterial::Diamond,
    TrimMaterial::Emerald,
    TrimMaterial::Gold,
    TrimMaterial::Iron,
    TrimMaterial::Lapis,
    TrimMaterial::Netherite,
    TrimMaterial::Quartz,
    TrimMaterial::Redstone,
    TrimMaterial::Resin,
  ];

  /// The lower-case id of the material, as the names of its palettes use
  /// it (description 7.5, L2948: "material names").
  pub fn name(self) -> &'static str {
    match self {
      TrimMaterial::Amethyst => "amethyst",
      TrimMaterial::Copper => "copper",
      TrimMaterial::Diamond => "diamond",
      TrimMaterial::Emerald => "emerald",
      TrimMaterial::Gold => "gold",
      TrimMaterial::Iron => "iron",
      TrimMaterial::Lapis => "lapis",
      TrimMaterial::Netherite => "netherite",
      TrimMaterial::Quartz => "quartz",
      TrimMaterial::Redstone => "redstone",
      TrimMaterial::Resin => "resin",
    }
  }

  /// The item that supplies the material on a smithing table (elytra
  /// spec, Armor trims, Materials; description L2620).
  pub fn item(self) -> ItemKind {
    match self {
      TrimMaterial::Amethyst => ItemKind::AmethystShard,
      TrimMaterial::Copper => ItemKind::CopperIngot,
      TrimMaterial::Diamond => ItemKind::Diamond,
      TrimMaterial::Emerald => ItemKind::Emerald,
      TrimMaterial::Gold => ItemKind::GoldIngot,
      TrimMaterial::Iron => ItemKind::IronIngot,
      TrimMaterial::Lapis => ItemKind::LapisLazuli,
      TrimMaterial::Netherite => ItemKind::NetheriteIngot,
      TrimMaterial::Quartz => ItemKind::NetherQuartz,
      TrimMaterial::Redstone => ItemKind::Redstone,
      TrimMaterial::Resin => ItemKind::ResinBrick,
    }
  }

  /// The material an item of `kind` supplies, or None when the item is
  /// no trim material.
  pub fn of_item(kind: ItemKind) -> Option<TrimMaterial> {
    TrimMaterial::ALL.into_iter().find(|m| m.item() == kind)
  }

  /// The colour of the material's line in a tooltip (description 6.7.2,
  /// L2620).
  pub fn color(self) -> Rgb {
    match self {
      TrimMaterial::Amethyst => Rgb::from_hex(0x9A5CC6),
      TrimMaterial::Copper => Rgb::from_hex(0xB4684D),
      TrimMaterial::Diamond => Rgb::from_hex(0x6EECD2),
      TrimMaterial::Emerald => Rgb::from_hex(0x11A036),
      TrimMaterial::Gold => Rgb::from_hex(0xDEB12D),
      TrimMaterial::Iron => Rgb::from_hex(0xECECEC),
      TrimMaterial::Lapis => Rgb::from_hex(0x416E97),
      TrimMaterial::Netherite => Rgb::from_hex(0x625859),
      TrimMaterial::Quartz => Rgb::from_hex(0xE3D4C4),
      TrimMaterial::Redstone => Rgb::from_hex(0x971607),
      TrimMaterial::Resin => Rgb::from_hex(0xFC7812),
    }
  }

  /// The disk code of the material: its index in `ALL` (R566).
  ///
  /// # Panics
  ///
  /// When `ALL` does not list the material, which cannot happen.
  pub fn code(self) -> u8 {
    let index = TrimMaterial::ALL
      .iter()
      .position(|m| *m == self)
      .expect("every trim material is listed in ALL");
    u8::try_from(index).expect("11 materials fit a u8")
  }

  /// The material of a disk code, or None when no material has the code.
  pub fn from_code(code: u8) -> Option<TrimMaterial> {
    TrimMaterial::ALL.get(usize::from(code)).copied()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::Content;
  use std::collections::HashSet;

  #[test]
  fn r566_there_are_11_materials_with_their_own_names_and_items() {
    assert_eq!(TrimMaterial::ALL.len(), 11, "elytra spec: 11 items");
    let names: HashSet<&str> =
      TrimMaterial::ALL.iter().map(|m| m.name()).collect();
    assert_eq!(names.len(), 11, "no two materials share a name");
    let items: HashSet<ItemKind> =
      TrimMaterial::ALL.iter().map(|m| m.item()).collect();
    assert_eq!(items.len(), 11, "no two materials share an item");
  }

  #[test]
  fn r566_every_material_item_is_in_the_catalog_and_reads_back() {
    let c = Content::get();
    for material in TrimMaterial::ALL {
      let kind = material.item();
      assert!(c.items.try_id(kind).is_some(), "{kind:?} has a row");
      assert_eq!(TrimMaterial::of_item(kind), Some(material));
    }
    assert_eq!(TrimMaterial::of_item(ItemKind::Stick), None);
    assert_eq!(TrimMaterial::of_item(ItemKind::Coal), None);
    assert_eq!(
      TrimMaterial::of_item(ItemKind::NetherQuartz),
      Some(TrimMaterial::Quartz),
      "the quartz item of this catalog is Nether Quartz"
    );
  }

  #[test]
  fn r566_a_material_code_is_its_place_and_reads_back() {
    for (i, material) in TrimMaterial::ALL.into_iter().enumerate() {
      assert_eq!(usize::from(material.code()), i, "{material:?}");
      assert_eq!(TrimMaterial::from_code(material.code()), Some(material));
    }
    assert_eq!(TrimMaterial::Amethyst.code(), 0);
    assert_eq!(TrimMaterial::Resin.code(), 10);
    assert_eq!(TrimMaterial::from_code(11), None, "no twelfth material");
  }

  #[test]
  fn r566_material_colours_follow_the_description() {
    assert_eq!(TrimMaterial::Amethyst.color(), Rgb::from_hex(0x9A5CC6));
    assert_eq!(TrimMaterial::Iron.color(), Rgb::from_hex(0xECECEC));
    assert_eq!(TrimMaterial::Resin.color(), Rgb::from_hex(0xFC7812));
  }
}
