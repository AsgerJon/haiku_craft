//! What the rest of the game asks the session about the End ships
//! (docs/end_ship_design.md, 6.3; R603, R605) and the house at their
//! harbour (R604), and what lies over the picture (R604, R618).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  BlockPos, ChunkPos, DimensionId, Drift, Rgb, ShipSight, Vec3,
};
use haiku_save::VoyageStage;

use super::Session;
use crate::near_ship::NearShip;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// More than a place may lose on the way through a drift and back, in
/// blocks: 4 million blocks out the numbers step by a billionth of one. Who
/// stands on a deck must not come to stand in the cell under it (R605).
const ROUNDING: f64 = 1.0e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The colour and the amount of two veils over one picture, of which `over`
/// lies over `under` (R618).
fn laid_over(under: (Rgb, f32), over: (Rgb, f32)) -> (Rgb, f32) {
  let amount = 1.0 - (1.0 - under.1) * (1.0 - over.1);
  if amount <= 0.0 {
    return over;
  }
  let share = (over.1 / amount).min(1.0);
  (under.0.lerp(over.0, share), amount)
}

impl Session {
  /// Where the player is in the land: his own place, or for one aboard the
  /// place where he is seen.
  pub fn place(&self) -> Vec3 {
    self.fleet.to_land(self.player.body.pos)
  }

  /// The ship the player is aboard, by the id of her site.
  pub fn aboard(&self) -> Option<ChunkPos> {
    self.fleet.aboard(self.player.body.pos).map(NearShip::id)
  }

  /// The drift of the space that the player's coordinates lie in.
  pub fn eye_drift(&self) -> Drift {
    self.fleet.drift_of(self.player.body.pos)
  }

  /// The ships that a frame draws: those in range, whose docks are kept
  /// loaded with the ring that they need to be drawn, in the dream the one
  /// that passes far out (R617), and behind them the pieces of the stage of
  /// the dragon that fall, which are drawn in the same way (R640).
  pub fn ship_sights(&self) -> Vec<ShipSight> {
    let shown = self.fleet.near.iter().filter(|near| near.shown);
    shown
      .map(|near| ShipSight {
        id: near.id(),
        chunks: near.ship.chunks(),
        drift: near.drift,
      })
      .chain(self.far_ship_sight())
      .chain(self.piece_sights())
      .collect()
  }

  /// The place of a body that a command sets down at the place `land` of the
  /// land: a place of the docks when it lies in the air of an End ship, by
  /// where she is seen now, and else itself (section 4.5 of the design;
  /// R605).
  pub(crate) fn own_space(&self, land: Vec3) -> Vec3 {
    let own = self.fleet.own_space(land);
    if own == land {
      land
    } else {
      own + Vec3::new(0.0, ROUNDING, 0.0)
    }
  }

  /// The cell that a command means by the cell `land` of the land: that of
  /// the End ship in whose air its middle lies, or itself (R605).
  ///
  /// A ship under way is parts of a block beside the cells of the land. So
  /// the command asks about one point of the cell, which lies `within` from
  /// its middle: `~` means the cell that he is in then, aboard as well.
  pub(crate) fn own_cell(&self, land: BlockPos, within: Vec3) -> BlockPos {
    let middle = land.center();
    let over = self.fleet.own_space(middle) - middle;
    if over == Vec3::ZERO {
      return land;
    }
    let hair = Vec3::new(ROUNDING, ROUNDING, ROUNDING);
    BlockPos::containing(middle + within + over + hair)
  }

  /// The whole ticks that the ship under the player has sailed, and those
  /// of her whole way; `None` for one who is not aboard a ship that sails.
  pub(super) fn voyage_ticks(&self) -> Option<(u32, u32)> {
    let near = self.fleet.aboard(self.player.body.pos)?;
    let voyage = near.voyage(&self.level.end)?;
    let sails = voyage.stage == VoyageStage::Sailing;
    sails.then(|| (voyage.ticks(), near.route.ticks()))
  }

  /// The colour that lies over the picture and how much of it, from 0 to 1:
  /// black as the player falls asleep, white on the way home from the dream,
  /// in the bath and in a fall off the island (R604, R618). The colour of
  /// the sleep lies over that of the bath and of the fall. Where none of
  /// them is, it is the white of a fall off the stage of the dragon, and
  /// else a flash of her story (docs/dragon_design.md, 9.4; R640).
  pub fn veil(&self, partial: f32) -> Option<(Rgb, f32)> {
    let white = self.harbour.veil(partial);
    let own = match (white, self.slumber.veil(partial)) {
      (Some(white), Some(sleep)) => Some(laid_over(white, sleep)),
      (white, sleep) => sleep.or(white),
    };
    own
      .or_else(|| self.catch_veil(partial))
      .or_else(|| self.flash_veil(partial))
  }

  /// The boxes of cells that nobody breaks or builds in, low and high
  /// corner, both included: those of each open ship in range
  /// (`NearShip::guarded`; R605), and in the End the house and the piers of
  /// the harbour (R604).
  pub(super) fn ward_boxes(&self) -> Vec<(BlockPos, BlockPos)> {
    let corner = |[x, y, z]: [i32; 3]| BlockPos::new(x, y, z);
    let mut out = Vec::new();
    for near in self.fleet.near.iter().filter(|near| near.open) {
      let guarded = near.guarded(&self.level.end);
      out.extend(guarded.iter().map(|b| (corner(b.lo), corner(b.hi))));
    }
    if self.dimension == DimensionId::End {
      out.extend(self.harbour_wards());
    }
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r618_two_veils_make_one_and_the_upper_one_hides_the_other() {
    let (black, white) = (Rgb::from_hex(0x000000), Rgb::from_hex(0xFFFFFF));
    assert_eq!(laid_over((white, 1.0), (black, 1.0)), (black, 1.0));
    assert_eq!(laid_over((white, 0.7), (black, 1.0)), (black, 1.0));
    // The clear one of a sleeper changes nothing.
    assert_eq!(laid_over((white, 0.5), (black, 0.0)), (white, 0.5));
    assert_eq!(laid_over((white, 0.0), (black, 0.0)), (black, 0.0));
    // Half of a half: three quarters of the picture are gone, and two
    // thirds of that is the black.
    let (grey, amount) = laid_over((white, 0.5), (black, 0.5));
    assert!((amount - 0.75).abs() < 1e-6, "{amount}");
    assert_eq!(grey, Rgb::from_hex(0x555555));
  }
}
