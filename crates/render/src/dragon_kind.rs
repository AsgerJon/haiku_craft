//! DragonKind: what a point of the mesh of the dragon belongs to
//! (docs/dragon_design.md, 23.4; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a point belongs to, by which `shaders/dragon.wgsl` chooses its look.
/// The numbers are those of the constants there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragonKind {
  /// The skin of neck, trunk and tail, which parts over the heart.
  Body = 0,
  /// The skin of the head, the arms and the legs.
  Skin = 1,
  /// Teeth, quills, keels and the crest: smooth, without scales.
  Horn = 2,
  /// The ball of an eye.
  Eye = 3,
  /// Palate and tongue.
  Mouth = 4,
  /// The thin skin of the wings, the collar and the leaf of the tail.
  Web = 5,
  /// Her heart.
  Heart = 6,
  /// A scale that has come loose.
  Flake = 7,
  /// The bones that shine through her in phase two.
  Fossil = 8,
  /// The curtains of light that take the place of the webs in phase two.
  Veil = 9,
  /// The walls of the hollow in which her heart hangs.
  Wall = 10,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::DragonKind;

  #[test]
  fn r649_the_shader_knows_each_kind_by_its_number() {
    let source = include_str!("shaders/dragon.wgsl");
    for (name, kind) in [
      ("BODY", DragonKind::Body),
      ("HORN", DragonKind::Horn),
      ("EYE", DragonKind::Eye),
      ("MOUTH", DragonKind::Mouth),
      ("WEB", DragonKind::Web),
      ("HEART", DragonKind::Heart),
      ("FLAKE", DragonKind::Flake),
      ("VEIL", DragonKind::Veil),
      ("WALL", DragonKind::Wall),
    ] {
      let line = format!("const {name}: u32 = {}u;", kind as u8);
      assert!(source.contains(&line), "the shader has no `{line}`");
    }
  }
}
