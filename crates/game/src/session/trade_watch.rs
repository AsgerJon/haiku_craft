//! The end of a visit to a villager that cannot trade any more (R576), and
//! what a villager says to a trade (R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{MobCue, MobKind};
use haiku_items::Menu;
use haiku_mobs::EntityKind;

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the villager may be from the player while its trading screen
/// stays open, in blocks. APPROX: the villager document gives no such
/// distance; it is that of the chest of a boat (R568).
const TRADE_REACH: f64 = 8.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Closes the trading screen when its villager is gone or dead, has
  /// turned into another creature (villager document, 13.4 and 13.6), or is
  /// more than `TRADE_REACH` blocks away, since it runs from a danger or
  /// hides (13.1, 13.2). A zombie villager gets the trades of the visit
  /// back, since it keeps its offers. Does nothing while no such screen is
  /// open. The session asks once a tick.
  pub(super) fn watch_trade(&mut self) {
    let menu = self.player.menu.as_ref();
    let Some(visit) = menu.and_then(Menu::trade_visit) else {
      return;
    };
    let from = self.player.body.pos;
    let serves = self.entities.get(visit.trader).is_some_and(|trader| {
      let trades = match &trader.kind {
        EntityKind::Mob(mob) => {
          mob.kind == MobKind::Villager && mob.health > 0.0
        }
        _ => false,
      };
      trades && (trader.body.pos - from).length() <= TRADE_REACH
    });
    if !serves {
      self.close_menu();
    }
  }

  /// Has the villager of the open trading screen answer to a click on one of
  /// its offers (L6270; R608): yes when it has traded, which has raised the
  /// business of the visit over `earned`, and no when it has refused. Does
  /// nothing while no such screen is open.
  pub(crate) fn answer_trade(&mut self, earned: u32) {
    let menu = self.player.menu.as_ref();
    let Some(visit) = menu.and_then(Menu::trade_visit) else {
      return;
    };
    let cue = if visit.business > earned {
      MobCue::Yes
    } else {
      MobCue::No
    };
    self.entities.cry(visit.trader, cue, &self.player);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
