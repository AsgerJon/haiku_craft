//! The lore signs of the stronghold reward rooms in the session (design
//! 12; R536, R668), and what land of before R669 has in those rooms and the
//! plan has no more.
//!
//! The generator hangs the two signs of a room on its wall, but it cannot
//! write their text (R531). When a chunk becomes `Full`, and when one is
//! read from the save, the session gives a sign there that has no text the
//! half of the fragment that it is for. That is idempotent: a sign with a
//! text is left alone, and so is a cell without a sign, so what a player
//! broke or wrote stays as he left it. Signs break; that is accepted.
//!
//! Land that was written before R668 has one sign that stands free in the
//! room and shows its edge to him who comes in, or, where the session has
//! never finished the chunk, the block that held its place. Land of before
//! R669 has a vault on every level. The block pass of the stronghold near
//! the player brings both to the plan of today (`mend_rewards`): the sign
//! moves to the wall, unless a player has written on it or broken it, and a
//! vault above the last level goes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, PropertyKey, RockKind, WoodType,
};
use haiku_core::{BlockPos, ChunkPos, DimensionId, Direction};
use haiku_gen::{
  PlanPoint, PointKind, StrongholdPlan, FORMER_SIGN, FORMER_VAULT,
};
use haiku_items::BlockEntity;
use haiku_world::SetBlockFlags;

use super::Session;
use crate::lore_text::LoreText;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The block that the generator left in the place of the sign before R668.
const PLACEHOLDER: BlockKind =
  BlockKind::Rock(RockKind::ChiseledStoneBricks);

/// The signs of the lore, as the generator hangs them (R668).
const LORE_SIGN: BlockKind = BlockKind::WoodWallSign(WoodType::DarkOak);

/// The side that they face: the wall is the south one.
const LORE_FACING: Direction = Direction::North;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Writes the lore signs in the chunk `chunk` of the Overworld: each sign
  /// of a stronghold plan that lies in it and has no text gets its half of
  /// the fragment of its level (design 12; R536, R668).
  ///
  /// Idempotent. A cell that holds no sign is left alone. Called when a
  /// chunk is finished, and when a chunk is read from the save.
  pub(super) fn place_lore(&mut self, chunk: ChunkPos) {
    if self.dimension != DimensionId::Overworld {
      return;
    }
    let sites = self.generator.stronghold_sites_meeting(chunk);
    for site in sites {
      let plan = self.generator.stronghold_plan(&site);
      for point in plan.points_of(PointKind::Lore) {
        if point.pos.chunk() == chunk {
          self.write_lore(point);
        }
      }
    }
  }

  /// Gives the sign at the lore cell `point` its text, if a sign without
  /// one hangs there, or one with the text of before R686, which had no
  /// colour and no wax. A sign on which a player has written stays his.
  fn write_lore(&mut self, point: &PlanPoint) {
    let at = point.pos;
    let (level, part) = (point.level, point.slot);
    let sign = matches!(self.kind_at(at), Some(BlockKind::WoodWallSign(_)));
    let ours = match self.block_entities.get(at) {
      None => true,
      Some(BlockEntity::Sign(text)) => {
        LoreText::is_unwaxed_sign(level, part, text)
      }
      Some(_) => false,
    };
    if sign && ours {
      let text = LoreText::sign_text(level, part);
      self
        .block_entities
        .insert(at, BlockEntity::Sign(Box::new(text)));
    }
  }

  /// Brings the reward rooms of `plan` in land of before R668 and R669 to
  /// the plan, as far as their chunks are there: moves the sign of a level
  /// to the wall, and takes the vault of a level away that pays nothing.
  ///
  /// Idempotent, and in new land it finds air and does nothing: it reads
  /// two cells a level, and the block pass calls it once a second at the
  /// most often.
  pub(super) fn mend_rewards(&mut self, plan: &StrongholdPlan) {
    for point in plan.points_of(PointKind::Former) {
      if !self.is_full(point.pos.chunk()) {
        continue;
      }
      match point.slot {
        FORMER_VAULT => self.take_old_vault(point.pos),
        FORMER_SIGN => self.move_old_sign(plan, point),
        other => panic!("no thing {other} stood in a reward room"),
      }
    }
  }

  /// Takes the vault away that stands at `at`, if one does. He who had not
  /// opened it gets nothing more from it (the owner; R669).
  fn take_old_vault(&mut self, at: BlockPos) {
    if self.kind_at(at) == Some(BlockKind::Vault) {
      self.write_cell(at, BlockStateId::AIR);
    }
  }

  /// Moves the sign that stands free at `point` to the wall of its room, as
  /// the two signs of today.
  ///
  /// It stays where it is when a player has written on it, and nothing
  /// happens when none stands there, for then a player has broken it. It
  /// waits while a cell on the wall is not free or not there, or the wall
  /// behind it is not.
  fn move_old_sign(&mut self, plan: &StrongholdPlan, point: &PlanPoint) {
    let old = point.pos;
    let ours = match self.kind_at(old) {
      Some(PLACEHOLDER) => true,
      Some(BlockKind::WoodSign(_)) => match self.block_entities.get(old) {
        Some(BlockEntity::Sign(text)) => {
          LoreText::is_former_sign(point.level, text)
        }
        _ => false,
      },
      _ => false,
    };
    if !ours {
      return;
    }
    let signs: Vec<PlanPoint> = plan
      .points_of(PointKind::Lore)
      .filter(|sign| sign.level == point.level)
      .copied()
      .collect();
    let free = signs.iter().all(|sign| {
      let wall = sign.pos.offset(LORE_FACING.opposite());
      let stands = plan.role_at(wall).is_some_and(|r| r.is_unbreakable());
      stands
        && self.is_full(sign.pos.chunk())
        && self.is_full(wall.chunk())
        && self.kind_at(sign.pos) == Some(BlockKind::Air)
        && self.kind_at(wall) != Some(BlockKind::Air)
    });
    if !free {
      return;
    }
    self.block_entities.remove(old);
    self.write_cell(old, BlockStateId::AIR);
    let blocks = &self.world.content().blocks;
    let facing = Direction::HORIZONTAL
      .iter()
      .position(|&d| d == LORE_FACING)
      .and_then(|i| u8::try_from(i).ok())
      .expect("the signs face a horizontal side");
    let state = blocks.with_value(
      blocks.default_state(LORE_SIGN),
      PropertyKey::HorizontalFacing,
      facing,
    );
    for sign in &signs {
      self.write_cell(sign.pos, state);
      self.write_lore(sign);
    }
  }

  /// The kind of the block at `at`, or `None` when its chunk is not there.
  fn kind_at(&self, at: BlockPos) -> Option<BlockKind> {
    let blocks = &self.world.content().blocks;
    self.world.block(at).map(|state| blocks.kind_of(state))
  }

  /// Writes `state` at `at`, in a chunk that is there, with its light and
  /// the work of its neighbours.
  ///
  /// # Panics
  ///
  /// When the world refuses the write, which it does not in such a chunk.
  fn write_cell(&mut self, at: BlockPos, state: BlockStateId) {
    self
      .world
      .set_block(at, state, SetBlockFlags::DEFAULT)
      .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
