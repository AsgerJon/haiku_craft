//! The reward vault of a stronghold in the session (design 12; R536): the
//! use of a Vault block, the credit it asks for, and what it pays. There is
//! one, on the last level (R669).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId, Direction};
use haiku_gen::{PointKind, StrongholdSite};

use super::{block_centre, Session};
use crate::vault_table::VaultTable;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What the player reads when he has not beaten the last wave.
const SHUT: &str =
  "The vault stays shut. Beat the last wave of this level to open it.";

/// What the player reads when the vault has paid him already.
const EMPTY: &str = "The vault is empty: you have taken its reward.";

/// What the player reads when the vault pays.
const OPENS: &str = "The vault opens and pays its reward.";

/// What the player reads when some of the reward did not fit his pack.
const SPILLED: &str = "Your pack is full: the rest lies at the vault.";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// The site and level of the stronghold whose reward vault is the block
  /// at `pos`, or `None` when no plan names `pos` as a vault: a Vault
  /// block of a trial chamber, one a player placed (design 12; R536), or
  /// one that an upper level had before R669.
  ///
  /// It asks the generator, not the stronghold watch, so the answer does
  /// not depend on where the player stands or on when the watch last ran.
  pub(super) fn vault_at(
    &self,
    pos: BlockPos,
  ) -> Option<(StrongholdSite, u8)> {
    if self.dimension != DimensionId::Overworld {
      return None;
    }
    for site in self.generator.stronghold_sites_meeting(pos.chunk()) {
      let plan = self.generator.stronghold_plan(&site);
      let named = plan.points_of(PointKind::Vault).find(|p| p.pos == pos);
      if let Some(point) = named {
        return Some((site, point.level));
      }
    }
    None
  }

  /// The use of the Vault block at `pos` by the player (design 12; R536).
  ///
  /// A Vault block that no plan names does nothing, as before. The vault
  /// of the last level pays when the player holds the credit of the last
  /// wave there and has not been paid by it: the items go
  /// into the inventory, and what does not fit lies above the vault
  /// (APPROX: the design does not say). A vault that stays shut says why.
  /// The payment is noted in the record at once, so a second use pays
  /// nothing.
  pub(super) fn use_vault(&mut self, pos: BlockPos) {
    let Some((site, level)) = self.vault_at(pos) else {
      return;
    };
    let record = &self.level.strongholds;
    if record.paid(site.index, level) {
      self.chat.push(EMPTY.to_owned());
      return;
    }
    if !record.has_champion_credit(site.index, level) {
      self.chat.push(SHUT.to_owned());
      return;
    }
    let c = self.world.content();
    let rewards = VaultTable::rewards(self.world.seed, site.index, c);
    self.level.strongholds.pay(site.index, level);
    let mut spilled = Vec::new();
    for (_, stack) in rewards {
      if let Some(rest) = self.player.inventory.insert(stack, c) {
        spilled.push(rest);
      }
    }
    self.chat.push(OPENS.to_owned());
    if !spilled.is_empty() {
      let above = block_centre(pos.offset(Direction::Up));
      self.entities.drop_stacks(above, spilled, &mut self.rng);
      self.chat.push(SPILLED.to_owned());
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
