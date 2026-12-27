//! What a creature becomes when it turns into another kind, and how the
//! cure of a zombie villager begins (villager document, 13.4 to 13.6;
//! R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, MobKind, StatusEffect};
use haiku_core::Rng;
use haiku_player::EffectInstance;

use super::Mob;
use crate::villager::cure::Cure;
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// This villager or zombie villager as a creature of the kind `into`: a
  /// zombie villager after a bite, a villager after a cure, or a witch after
  /// a lightning strike (villager document, 13.4 to 13.6). It keeps nothing
  /// of its body but its childhood, and the state of a villager moves over
  /// as far as the document keeps it (`Villager::carry_over`). A witch is
  /// grown and has no such state.
  ///
  /// A zombie villager and a witch made in this way never vanish because the
  /// player is far away. The document says so of the witch. APPROX for the
  /// zombie villager: a named trader must not be gone when its player comes
  /// back with the apple. APPROX: the new creature is at full health and
  /// without effects.
  ///
  /// # Panics
  ///
  /// When it is neither a villager nor a zombie villager.
  pub(crate) fn turned(
    &mut self,
    into: MobKind,
    content: &Content,
    rng: &mut Rng,
  ) -> Mob {
    let state = self.villager.take().expect("only villagers turn");
    let mut next = Mob::new(into, content, rng);
    next.persistent = into != MobKind::Villager;
    if Villager::kept_by(into) {
      next.villager = Some(Box::new(state.carry_over()));
      next.growth = self.growth;
    }
    next
  }

  /// The use of a golden apple by the player: it begins the cure of a zombie
  /// villager that has the Weakness effect (villager document, 13.5).
  /// Weakness ends at once, and Strength begins, which ends when the cure
  /// does. Returns false, and changes nothing, for every other creature and
  /// while a cure runs (APPROX: a second apple is not used up).
  ///
  /// APPROX: the document gives Strength no level, so it is level I. The
  /// creature does not vanish from here on, whatever made it.
  pub(crate) fn start_cure(&mut self, rng: &mut Rng) -> bool {
    let weak = self.effects.get(StatusEffect::Weakness).is_some();
    if self.kind != MobKind::ZombieVillager || !weak {
      return false;
    }
    let state = self.villager.as_deref_mut();
    let villager = state.expect("a zombie villager keeps its state");
    if villager.cure.is_some() {
      return false;
    }
    villager.cure = Some(Cure::begin(rng));
    self.effects.remove(StatusEffect::Weakness);
    self.effects.add(EffectInstance {
      duration: None,
      ..EffectInstance::timed(StatusEffect::Strength, 0, 1)
    });
    self.persistent = true;
    true
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
