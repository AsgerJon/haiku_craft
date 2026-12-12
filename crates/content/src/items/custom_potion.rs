//! CustomPotion: the extra effects and colour a potion stack carries on
//! top of its type (potion spec, Overview; R547).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::PotionEffect;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a custom potion adds to its type (potion spec, Overview: "Custom
/// potions can also carry extra effects, a custom colour and a custom
/// name on top of the type. Commands and loot use this; brewing never
/// does"; R547).
///
/// The custom name is the stack's own name (`ItemStack::name`), so it is
/// not repeated here. A stack carries a `CustomPotion` only when it has
/// at least one extra effect or a colour.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CustomPotion {
  /// The custom colour, which wins over the colour the effects give.
  pub color: Option<Rgb>,
  /// The extra effects, applied after those of the type.
  pub effects: Vec<PotionEffect>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CustomPotion {
  /// Whether this carries nothing: no colour and no extra effect.
  pub fn is_empty(&self) -> bool {
    self.color.is_none() && self.effects.is_empty()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r547_a_custom_potion_with_nothing_is_empty() {
    let none = CustomPotion {
      color: None,
      effects: Vec::new(),
    };
    assert!(none.is_empty());
    let colored = CustomPotion {
      color: Some(Rgb::from_hex(0x102030)),
      effects: Vec::new(),
    };
    assert!(!colored.is_empty());
  }
}
