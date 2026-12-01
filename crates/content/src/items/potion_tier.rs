//! PotionTier: the plain, long, or strong form of a potion (Spec 10.11).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The tier of a potion: the base form, the Redstone-extended long form,
/// or the Glowstone-amplified strong form (Spec 10.11, 7.6.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PotionTier {
  /// The base form.
  Normal,
  /// The long form, made with Redstone Dust (L2965).
  Long,
  /// The strong form, made with Glowstone Dust (L2966).
  Strong,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PotionTier {
  /// Every tier, in declaration order.
  pub const ALL: [PotionTier; 3] =
    [PotionTier::Normal, PotionTier::Long, PotionTier::Strong];
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
