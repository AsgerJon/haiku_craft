//! The lore signs of the stronghold reward rooms in the session (design
//! 12; R536).
//!
//! The generator cannot write sign text, so it leaves a placeholder block
//! at the lore cell of each reward room (R531). When a chunk becomes
//! `Full`, and when one is read from the save, the session replaces the
//! placeholder with a standing sign that holds the fragment of the level.
//! Both steps are idempotent: a cell that is no placeholder is left
//! alone, so a sign is never made twice, and a sign that a player broke
//! or wrote on stays as he left it. Signs are breakable; that is
//! accepted.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, PropertyKey, RockKind, WoodType,
};
use haiku_core::{BlockPos, ChunkPos, DimensionId};
use haiku_gen::{PlanPart, PointKind, StrongholdPlan};
use haiku_items::BlockEntity;
use haiku_world::{ChunkStatus, SetBlockFlags};

use super::Session;
use crate::lore_text::LoreText;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The block the generator leaves where the lore goes (R531).
const PLACEHOLDER: BlockKind =
  BlockKind::Rock(RockKind::ChiseledStoneBricks);

/// The wood of the lore signs (APPROX: the design names none; dark oak
/// suits the dark masonry).
const SIGN_WOOD: WoodType = WoodType::DarkOak;

/// The number of turns of a standing sign (R374).
const SIGN_STEPS: i32 = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The rotation step of a standing sign at `at` whose front faces the
/// middle of the reward room of `level` in `plan` (R374: step 0 faces
/// north and each step turns 22.5 degrees clockwise). South when the
/// sign stands in the middle of the room.
///
/// # Panics
///
/// When the plan holds no reward room of `level`.
pub(super) fn sign_rotation(
  plan: &StrongholdPlan,
  level: u8,
  at: BlockPos,
) -> u8 {
  let room = plan
    .boxes_of(PlanPart::Reward)
    .find(|b| b.level == level)
    .expect("every built level has its reward room");
  let mid = |lo: i32, hi: i32| f64::from(lo + hi) / 2.0 + 0.5;
  let dx = mid(room.area.lo[0], room.area.hi[0]) - (f64::from(at.x) + 0.5);
  let dz = mid(room.area.lo[2], room.area.hi[2]) - (f64::from(at.z) + 0.5);
  if dx.abs() < 0.25 && dz.abs() < 0.25 {
    return 8;
  }
  let turns = dx.atan2(-dz) / std::f64::consts::TAU * f64::from(SIGN_STEPS);
  let step = (turns.round() as i32).rem_euclid(SIGN_STEPS);
  u8::try_from(step).expect("a step is 0 to 15")
}

impl Session {
  /// Puts the lore signs into the chunk `chunk` of the Overworld: at each
  /// lore cell of a stronghold plan that lies in it, a placeholder block
  /// becomes a standing sign with the fragment of its level, and a sign
  /// without text gets its text (design 12; R536).
  ///
  /// Idempotent. A cell that holds neither the placeholder nor a sign is
  /// left alone. Called when a chunk is finished, before its first light
  /// is made, and when a chunk is read from the save.
  pub(super) fn place_lore(&mut self, chunk: ChunkPos) {
    if self.dimension != DimensionId::Overworld {
      return;
    }
    let sites = self.generator.stronghold_sites_meeting(chunk);
    for site in sites {
      let plan = self.generator.stronghold_plan(&site);
      for point in plan.points_of(PointKind::Lore) {
        if point.pos.chunk() == chunk {
          let rotation = sign_rotation(&plan, point.level, point.pos);
          self.set_lore_sign(point.pos, point.level, rotation);
        }
      }
    }
  }

  /// Makes the lore cell `at` of `level` hold its sign, as far as the
  /// cell allows (see `place_lore`).
  fn set_lore_sign(&mut self, at: BlockPos, level: u8, rotation: u8) {
    let c = self.world.content();
    let Some(state) = self.world.block(at) else {
      return;
    };
    let kind = c.blocks.kind_of(state);
    if kind == PLACEHOLDER {
      let base = c.blocks.default_state(BlockKind::WoodSign(SIGN_WOOD));
      let sign: BlockStateId =
        c.blocks
          .with_value(base, PropertyKey::Rotation, rotation);
      let full = self
        .world
        .chunk(at.chunk())
        .is_some_and(|ch| ch.status == ChunkStatus::Full);
      let flags = if full {
        SetBlockFlags::DEFAULT
      } else {
        SetBlockFlags::RAW
      };
      self
        .world
        .set_block(at, sign, flags)
        .expect("the lore cell lies in a loaded chunk");
    } else if !matches!(kind, BlockKind::WoodSign(_)) {
      return;
    }
    if self.block_entities.get(at).is_none() {
      let text = LoreText::sign_text(level);
      self
        .block_entities
        .insert(at, BlockEntity::Sign(Box::new(text)));
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
