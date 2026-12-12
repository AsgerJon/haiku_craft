//! The R536 checks that run the session: the vault of a reward room
//! through the player's use of the block (design 15, T9), the lore signs
//! that appear when a chunk loads, and the thrown eye (design 6.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::rc::Rc;
use std::sync::Arc;

use haiku_audio::Audio;
use haiku_content::{
  BlockKind, Content, ItemKind, PropertyKey, RockKind, WoodType,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, Vec3};
use haiku_gen::{PlanPart, PointKind, StrongholdPlan, StrongholdSite};
use haiku_items::{BlockEntity, Hand, ItemStack, SignSide};
use haiku_mobs::EntityKind;
use haiku_player::{GameMode, PlayerInput};
use haiku_save::{LevelData, SaveLayout, StrongholdRecord, WorldSave};
use haiku_world::{
  Chunk, ChunkStatus, Clock, Difficulty, GameRules, SetBlockFlags, Weather,
};

use super::Session;
use crate::chunk_budget::ChunkBudget;
use crate::lore_text::LoreText;
use crate::reward_tier::RewardTier;
use crate::vault_table::VaultTable;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seed of the test worlds.
const SEED: i64 = 5;

/// The ticks a thrown eye needs to end its flight, and one more.
const FLIGHT: u32 = 62;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A session with the vaults of the first stronghold built as blocks.
struct VaultRooms {
  /// The session.
  session: Session,
  /// The site of the stronghold.
  site: StrongholdSite,
  /// The level and cell of each vault, by level.
  vaults: Vec<(u8, BlockPos)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A new folder for a test world, emptied first.
fn scratch(tag: &str) -> std::path::PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_rewards_{tag}_{}", std::process::id()));
  if dir.exists() {
    std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
  }
  std::fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

/// A session on a new world of `SEED`.
fn session_in(tag: &str) -> Session {
  let c = Content::get();
  let dir = scratch(tag);
  let level = LevelData {
    world_name: "rewards".to_owned(),
    seed: SEED,
    game_time: 0,
    clock: Clock::new(),
    weather: Weather::new(&mut Rng::new(1)),
    spawn: BlockPos::new(0, 64, 0),
    spawn_angle: 0.0,
    default_game_mode: GameMode::Survival,
    difficulty: Difficulty::Normal,
    difficulty_locked: false,
    commands_allowed: false,
    rules: GameRules::new(),
    last_played_ms: 0,
    created_ms: None,
    version_history: Vec::new(),
    dimension: haiku_core::DimensionId::Overworld,
    portals: Vec::new(),
    strongholds: StrongholdRecord::new(),
  };
  let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
  let save = WorldSave::create(&layout, "world", &level, c)
    .expect("the world folder is new");
  let audio = Rc::new(Audio::silent());
  Session::create(save, level, c, 1, audio).expect("the session opens")
}

/// Marks every chunk of the load radius that holds none as asked of a
/// worker, so that no terrain is generated and the world holds only what
/// the test loads.
fn hold_missing(session: &mut Session) {
  let centre = session.player_chunk();
  let reach = session.load_radius();
  for dz in -reach..=reach {
    for dx in -reach..=reach {
      let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
      if session.world.chunk(pos).is_none() {
        session.pending.insert(pos);
      }
    }
  }
}

/// Loads empty `Decorated` chunks in the 3 by 3 around `centre` that are
/// not loaded yet.
fn load_nine(session: &mut Session, centre: ChunkPos) {
  for dz in -1..=1 {
    for dx in -1..=1 {
      let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
      if session.world.chunk(pos).is_some() {
        continue;
      }
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      chunk.status = ChunkStatus::Decorated;
      session.world.insert_chunk(chunk);
    }
  }
}

/// Writes a block of `kind` at `at` without follow-up work.
fn put(session: &mut Session, at: BlockPos, kind: BlockKind) {
  let state = Content::get().blocks.default_state(kind);
  session
    .world
    .set_block(at, state, SetBlockFlags::RAW)
    .expect("the cell lies in a loaded chunk");
}

/// The stone block kind of the floors.
fn stone() -> BlockKind {
  BlockKind::Rock(RockKind::Stone)
}

/// The nearest stronghold to the origin, with a Vault block standing at
/// each of its vault cells and a floor three cells south of each.
fn vault_rooms(tag: &str) -> VaultRooms {
  let mut session = session_in(tag);
  let site = session.generator.stronghold_site_nearest(0, 0);
  let plan = session.generator.stronghold_plan(&site);
  let vaults: Vec<(u8, BlockPos)> = plan
    .points_of(PointKind::Vault)
    .map(|p| (p.level, p.pos))
    .collect();
  assert!(vaults.len() >= 3, "every built level has its vault");
  for (_, at) in &vaults {
    load_nine(&mut session, at.chunk());
  }
  for (_, at) in &vaults {
    put(&mut session, *at, BlockKind::Vault);
    put(&mut session, BlockPos::new(at.x, at.y - 2, at.z - 3), stone());
  }
  VaultRooms {
    session,
    site,
    vaults,
  }
}

/// Puts the player three cells south of the vault at `vault`, on the
/// floor, and presses use on it for one tick, as the player does. Returns
/// the lines the tick said.
fn press_on(session: &mut Session, vault: BlockPos) -> Vec<String> {
  session.player.body.pos = Vec3::new(
    f64::from(vault.x) + 0.5,
    f64::from(vault.y) - 1.0,
    f64::from(vault.z) - 2.5,
  );
  session.player.body.velocity = Vec3::ZERO;
  hold_missing(session);
  let press = PlayerInput {
    use_item: true,
    use_held: true,
    ..PlayerInput::default()
  };
  let lines = session.tick(&press).expect("the tick runs");
  hold_missing(session);
  session
    .tick(&PlayerInput::default())
    .expect("the release tick runs");
  lines
}

/// What the player carries, one stack per slot.
fn pack(session: &Session) -> Vec<ItemStack> {
  (0..41)
    .filter_map(|i| session.player.inventory.slot(i).cloned())
    .collect()
}

/// Whether `have` holds every stack of `want` and nothing else.
fn same_items(have: &[ItemStack], want: &[ItemStack]) -> bool {
  let mut left = have.to_vec();
  for stack in want {
    match left.iter().position(|s| s == stack) {
      Some(i) => {
        left.remove(i);
      }
      None => return false,
    }
  }
  left.is_empty()
}

/// The stacks the vault of `level` pays in `session`'s world.
fn owed(
  session: &Session,
  site: &StrongholdSite,
  level: u8,
) -> Vec<ItemStack> {
  VaultTable::rewards(session.world.seed, site.index, level, Content::get())
    .into_iter()
    .map(|(_, stack)| stack)
    .collect()
}

/// The item stacks lying as entities in `session`.
fn lying(session: &Session) -> Vec<ItemStack> {
  session
    .entities
    .ids()
    .into_iter()
    .filter_map(|id| session.entities.get(id))
    .filter_map(|e| match &e.kind {
      EntityKind::Item(item) => Some(item.stack.clone()),
      _ => None,
    })
    .collect()
}

/// A stronghold site with five levels, found by walking over the world,
/// with its plan.
fn five_level_site(
  session: &Session,
) -> (StrongholdSite, Arc<StrongholdPlan>) {
  for x in (-5000..=5000).step_by(700) {
    for z in (-5000..=5000).step_by(700) {
      let site = session.generator.stronghold_site_nearest(x, z);
      if site.levels == 5 {
        let plan = session.generator.stronghold_plan(&site);
        return (site, plan);
      }
    }
  }
  panic!("no site with five levels near the origin of seed {SEED}");
}

/// The lore cells of `plan` with their levels.
fn lore_cells(plan: &StrongholdPlan) -> Vec<(u8, BlockPos)> {
  plan
    .points_of(PointKind::Lore)
    .map(|p| (p.level, p.pos))
    .collect()
}

/// A session that holds every chunk of the lore cells of a five-level
/// site, as `Decorated` chunks with the placeholder block at each lore
/// cell, as the generator leaves them.
fn lore_session(tag: &str) -> (Session, Vec<(u8, BlockPos)>) {
  let mut session = session_in(tag);
  let (_, plan) = five_level_site(&session);
  let cells = lore_cells(&plan);
  assert_eq!(cells.len(), 5, "a five-level site has five lore cells");
  for (_, at) in &cells {
    load_nine(&mut session, at.chunk());
  }
  let placeholder = BlockKind::Rock(RockKind::ChiseledStoneBricks);
  for (_, at) in &cells {
    put(&mut session, *at, placeholder);
  }
  (session, cells)
}

/// The cells of `session` that hold a sign entity, sorted.
fn sign_cells(session: &Session) -> Vec<BlockPos> {
  let mut cells: Vec<BlockPos> = session
    .block_entities
    .positions()
    .into_iter()
    .filter(|p| {
      matches!(session.block_entities.get(*p), Some(BlockEntity::Sign(_)))
    })
    .collect();
  cells.sort_by_key(|p| (p.x, p.y, p.z));
  cells
}

/// Finishes the chunks that are ready, as the chunk step does.
fn finish_all(session: &mut Session) {
  let centre = session.player_chunk();
  session.finish_ready(centre, &mut ChunkBudget::unlimited());
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r536_t9_a_vault_pays_with_the_credit_and_once() {
    let mut rooms = vault_rooms("pays");
    let (level, at) = rooms.vaults[0];
    let site = rooms.site.index;
    let want = owed(&rooms.session, &rooms.site, level);

    // No credit at all: shut, and nothing is paid.
    let lines = press_on(&mut rooms.session, at);
    assert!(lines.iter().any(|l| l.contains("stays shut")), "{lines:?}");
    assert!(pack(&rooms.session).is_empty());
    assert!(!rooms.session.level.strongholds.paid(site, level));

    // The two rank credits of the level do not open it.
    let record = &mut rooms.session.level.strongholds;
    record.grant(site, level, 0);
    record.grant(site, level, 1);
    let lines = press_on(&mut rooms.session, at);
    assert!(lines.iter().any(|l| l.contains("stays shut")), "{lines:?}");
    assert!(pack(&rooms.session).is_empty());

    // The champion credit opens it, and it pays what the table states.
    rooms.session.level.strongholds.grant(site, level, 2);
    let lines = press_on(&mut rooms.session, at);
    assert!(lines.iter().any(|l| l.contains("opens")), "{lines:?}");
    assert!(same_items(&pack(&rooms.session), &want));
    let count = |tier| VaultTable::count(level, tier);
    let sum = count(RewardTier::Good)
      + count(RewardTier::Rare)
      + count(RewardTier::Unique);
    assert_eq!(want.len(), sum);
    assert!(rooms.session.level.strongholds.paid(site, level));

    // Once: a second use pays nothing more and says so.
    let lines = press_on(&mut rooms.session, at);
    assert!(lines.iter().any(|l| l.contains("empty")), "{lines:?}");
    assert!(same_items(&pack(&rooms.session), &want));
    rooms.session.close().expect("closes");
  }

  #[test]
  fn r536_t9_each_level_asks_for_its_own_champion() {
    let mut rooms = vault_rooms("levels");
    let (l1, a1) = rooms.vaults[0];
    let (l2, a2) = rooms.vaults[1];
    assert_ne!(l1, l2);
    let site = rooms.site.index;
    // The credit of the first level's champion opens the first vault
    // only.
    rooms.session.level.strongholds.grant(site, l1, 2);
    let lines = press_on(&mut rooms.session, a2);
    assert!(lines.iter().any(|l| l.contains("stays shut")), "{lines:?}");
    assert!(pack(&rooms.session).is_empty());
    assert!(!rooms.session.level.strongholds.paid(site, l2));
    press_on(&mut rooms.session, a1);
    let want1 = owed(&rooms.session, &rooms.site, l1);
    assert!(same_items(&pack(&rooms.session), &want1));
    // The second level pays on its own credit, and adds to the pack.
    rooms.session.level.strongholds.grant(site, l2, 2);
    press_on(&mut rooms.session, a2);
    let mut both = want1;
    both.extend(owed(&rooms.session, &rooms.site, l2));
    assert!(same_items(&pack(&rooms.session), &both));
    assert!(rooms.session.level.strongholds.paid(site, l1));
    assert!(rooms.session.level.strongholds.paid(site, l2));
    rooms.session.close().expect("closes");
  }

  #[test]
  fn r536_a_reward_that_does_not_fit_lies_at_the_vault() {
    let mut rooms = vault_rooms("spill");
    let (level, at) = rooms.vaults[0];
    let site = rooms.site.index;
    rooms.session.level.strongholds.grant(site, level, 2);
    let c = Content::get();
    let cobble = ItemStack::of(ItemKind::Block(stone()), 64, c);
    let mut filler = 0;
    let inventory = &mut rooms.session.player.inventory;
    while inventory.insert(cobble.clone(), c).is_none() {
      filler += 1;
      assert!(filler < 100, "the pack fills up");
    }
    let before = pack(&rooms.session).len();
    let lines = press_on(&mut rooms.session, at);
    assert!(lines.iter().any(|l| l.contains("pack is full")), "{lines:?}");
    assert_eq!(pack(&rooms.session).len(), before, "no slot was free");
    let want = owed(&rooms.session, &rooms.site, level);
    let on_ground: Vec<ItemStack> = lying(&rooms.session)
      .into_iter()
      .filter(|s| s.def(c).kind != ItemKind::Block(stone()))
      .collect();
    assert!(same_items(&on_ground, &want), "{on_ground:?} vs {want:?}");
    assert!(rooms.session.level.strongholds.paid(site, level));
    rooms.session.close().expect("closes");
  }

  #[test]
  fn r536_a_vault_block_outside_a_reward_room_does_nothing() {
    let mut session = session_in("elsewhere");
    load_nine(&mut session, ChunkPos::new(0, 0));
    let at = BlockPos::new(3, 70, 3);
    put(&mut session, at, BlockKind::Vault);
    put(&mut session, BlockPos::new(3, 68, 0), stone());
    assert!(session.vault_at(at).is_none());
    // Even with every credit, it pays nothing and says nothing.
    for site in 0..5 {
      for level in 1..=5 {
        session.level.strongholds.grant(site, level, 2);
      }
    }
    let before = session.level.strongholds.clone();
    let lines = press_on(&mut session, at);
    assert!(lines.iter().all(|l| !l.contains("vault")), "{lines:?}");
    assert!(pack(&session).is_empty());
    assert_eq!(session.level.strongholds, before);
    session.close().expect("closes");
  }

  #[test]
  fn r536_every_vault_cell_of_a_plan_is_found_and_no_other() {
    let session = session_in("vault_at");
    let site = session.generator.stronghold_site_nearest(0, 0);
    let plan = session.generator.stronghold_plan(&site);
    for point in plan.points_of(PointKind::Vault) {
      let found = session.vault_at(point.pos).expect("a vault cell");
      assert_eq!((found.0.index, found.1), (site.index, point.level));
      let beside = point.pos.offset(haiku_core::Direction::East);
      assert!(session.vault_at(beside).is_none());
    }
  }

  #[test]
  fn r536_the_five_lore_signs_appear_when_the_chunks_finish() {
    let (mut session, cells) = lore_session("lore_finish");
    assert!(sign_cells(&session).is_empty());
    finish_all(&mut session);
    let signs = sign_cells(&session);
    assert_eq!(signs.len(), 5, "{signs:?}");
    for (level, at) in &cells {
      let state = session.world.block(*at).expect("loaded");
      let kind = Content::get().blocks.kind_of(state);
      assert!(matches!(kind, BlockKind::WoodSign(_)), "{at:?}: {kind:?}");
      let Some(BlockEntity::Sign(text)) = session.block_entities.get(*at)
      else {
        panic!("no sign text at {at:?}");
      };
      assert_eq!(**text, LoreText::sign_text(*level), "level {level}");
      assert_eq!(
        text.line(SignSide::Front, 0),
        LoreText::lines(*level)[0][0]
      );
    }
    session.close().expect("closes");
  }

  #[test]
  fn r536_placing_the_lore_again_changes_nothing() {
    let (mut session, cells) = lore_session("lore_again");
    finish_all(&mut session);
    let first = sign_cells(&session);
    for _ in 0..3 {
      for (_, at) in &cells {
        session.place_lore(at.chunk());
      }
    }
    assert_eq!(sign_cells(&session), first, "no sign is made twice");
    // A sign that a player wrote on keeps his text.
    let (_, edited) = cells[1];
    let mut text = haiku_items::SignText::default();
    text.set_line(SignSide::Front, 0, "mine");
    session.block_entities.remove(edited);
    session
      .block_entities
      .insert(edited, BlockEntity::Sign(Box::new(text.clone())));
    session.place_lore(edited.chunk());
    assert_eq!(
      session.block_entities.get(edited),
      Some(&BlockEntity::Sign(Box::new(text)))
    );
    // A sign that a player broke is not made again.
    let (_, broken) = cells[2];
    let air = haiku_content::BlockStateId::AIR;
    session
      .world
      .set_block(broken, air, SetBlockFlags::RAW)
      .expect("loaded");
    session.block_entities.remove(broken);
    session.place_lore(broken.chunk());
    assert_eq!(
      session.world.block(broken),
      Some(haiku_content::BlockStateId::AIR)
    );
    assert!(session.block_entities.get(broken).is_none());
    session.close().expect("closes");
  }

  #[test]
  fn r536_a_reloaded_chunk_keeps_one_sign_and_an_old_save_gets_it() {
    let (mut session, cells) = lore_session("lore_reload");
    finish_all(&mut session);
    assert_eq!(sign_cells(&session).len(), 5);
    let before = sign_cells(&session);
    // Unload every chunk into the save queue and read them back.
    let all = session.world.chunk_positions();
    let records = session.capture_unloads(all);
    session.save.queue_unloaded(records);
    session.unloaded.clear();
    assert!(sign_cells(&session).is_empty(), "the signs left with them");
    for (_, at) in &cells {
      let mut budget = ChunkBudget::unlimited();
      session
        .fill_missing(at.chunk(), 0, &mut budget)
        .expect("the chunk reads back");
    }
    assert_eq!(sign_cells(&session), before, "one sign each, not two");

    // An old save: chunks that hold the placeholder and no entity.
    let (mut old, cells) = lore_session("lore_old_save");
    let all = old.world.chunk_positions();
    let records = old.capture_unloads(all);
    old.save.queue_unloaded(records);
    old.unloaded.clear();
    for (_, at) in &cells {
      let mut budget = ChunkBudget::unlimited();
      old
        .fill_missing(at.chunk(), 0, &mut budget)
        .expect("the chunk reads back");
    }
    assert_eq!(sign_cells(&old).len(), 5, "the reading repaired them");
    session.close().expect("closes");
    old.close().expect("closes");
  }

  #[test]
  fn r536_a_lore_sign_faces_into_its_reward_room() {
    let session = session_in("lore_facing");
    let (_, plan) = five_level_site(&session);
    for (level, at) in lore_cells(&plan) {
      let room = plan
        .boxes_of(PlanPart::Reward)
        .find(|b| b.level == level)
        .expect("a reward room");
      let step = super::super::lore::sign_rotation(&plan, level, at);
      let angle = f64::from(step) * std::f64::consts::TAU / 16.0;
      let (fx, fz) = (angle.sin(), -angle.cos());
      let mid = |lo: i32, hi: i32| f64::from(lo + hi) / 2.0 + 0.5;
      let dx = mid(room.area.lo[0], room.area.hi[0]) - f64::from(at.x) - 0.5;
      let dz = mid(room.area.lo[2], room.area.hi[2]) - f64::from(at.z) - 0.5;
      let along = (fx * dx + fz * dz) / dx.hypot(dz);
      assert!(along > 0.9, "level {level}: faces {along} of the room");
    }
  }

  #[test]
  fn r536_a_lore_sign_is_a_dark_oak_sign_with_a_rotation() {
    let (mut session, cells) = lore_session("lore_block");
    finish_all(&mut session);
    let c = Content::get();
    for (_, at) in &cells {
      let state = session.world.block(*at).expect("loaded");
      assert_eq!(
        c.blocks.kind_of(state),
        BlockKind::WoodSign(WoodType::DarkOak)
      );
      assert!(c.blocks.value(state, PropertyKey::Rotation).is_some());
    }
    session.close().expect("closes");
  }

  /// Puts the player at `from` with an eye of ender in hand, looking
  /// straight up, loads the chunks around, and presses use.
  fn throw_from(session: &mut Session, from: Vec3) {
    let home = BlockPos::containing(from).chunk();
    for dz in -1..=1 {
      for dx in -1..=1 {
        load_nine(session, ChunkPos::new(home.x + dx, home.z + dz));
      }
    }
    session.player.body.pos = from;
    session.player.body.velocity = Vec3::ZERO;
    session.player.abilities.flying = true;
    let c = Content::get();
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::EyeOfEnder, 3, c));
    hold_missing(session);
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      pitch: -90.0,
      ..PlayerInput::default()
    };
    session.tick(&press).expect("the tick runs");
  }

  /// The eyes flying in `session`.
  fn flying_eyes(session: &Session) -> usize {
    session
      .entities
      .ids()
      .into_iter()
      .filter_map(|id| session.entities.get(id))
      .filter(|e| {
        matches!(
          &e.kind,
          EntityKind::Thrown(t)
            if t.kind == haiku_content::ThrownKind::EyeOfEnder
        )
      })
      .count()
  }

  #[test]
  fn r536_an_eye_thrown_in_the_air_flies_toward_the_nearest_door() {
    let mut session = session_in("eye_air");
    let door = session.generator.stronghold_site_nearest(0, 0).door();
    let c = Content::get();
    let eye = c.items.id(ItemKind::EyeOfEnder);
    // From four sides, 90 cells off, so the door is the nearest one.
    for (dx, dz) in [(90, 0), (-90, 0), (0, 90), (0, -90)] {
      let from = Vec3::new(
        f64::from(door.x + dx) + 0.5,
        120.0,
        f64::from(door.z + dz) + 0.5,
      );
      throw_from(&mut session, from);
      assert_eq!(flying_eyes(&session), 1, "from ({dx}, {dz})");
      let left = session.player.inventory.count(eye);
      for _ in 0..FLIGHT {
        hold_missing(&mut session);
        session.tick(&PlayerInput::default()).expect("runs");
      }
      assert_eq!(flying_eyes(&session), 0, "from ({dx}, {dz})");
      let landed: Vec<Vec3> = session
        .entities
        .ids()
        .into_iter()
        .filter_map(|id| session.entities.get(id))
        .filter_map(|e| match &e.kind {
          EntityKind::Item(i)
            if i.stack.def(c).kind == ItemKind::EyeOfEnder =>
          {
            Some(e.body.pos)
          }
          _ => None,
        })
        .collect();
      assert_eq!(landed.len(), 1, "it lies as an item, from ({dx}, {dz})");
      let to_door = |p: Vec3| {
        (p.x - f64::from(door.x) - 0.5).hypot(p.z - f64::from(door.z) - 0.5)
      };
      let gain = to_door(from) - to_door(landed[0]);
      assert!(gain > 15.0, "from ({dx}, {dz}) it came {gain} nearer");
      assert_eq!(left, 2, "one eye of three left the hand");
      // Take the item away and refill, for the next direction.
      let ids = session.entities.ids();
      for id in ids {
        session.entities.remove(id);
      }
    }
    session.close().expect("closes");
  }

  #[test]
  fn r536_an_eye_used_on_a_frame_or_a_pedestal_is_not_thrown() {
    let mut session = session_in("eye_blocks");
    load_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let floor = BlockPos::new(8, 68, 5);
    put(&mut session, floor, stone());
    let frame = BlockPos::new(8, 70, 9);
    put(&mut session, frame, BlockKind::EndPortalFrame);
    let pedestal = BlockPos::new(8, 70, 13);
    put(&mut session, pedestal, BlockKind::Pedestal);
    for (target, name) in [(frame, "frame"), (pedestal, "pedestal")] {
      let stand_z = f64::from(target.z) - 3.5;
      session.player.body.pos = Vec3::new(8.5, 69.0, stand_z);
      session.player.body.velocity = Vec3::ZERO;
      put(&mut session, BlockPos::new(8, 68, target.z - 4), stone());
      *session.player.inventory.hand_mut(Hand::Main) =
        Some(ItemStack::of(ItemKind::EyeOfEnder, 2, c));
      hold_missing(&mut session);
      let press = PlayerInput {
        use_item: true,
        use_held: true,
        ..PlayerInput::default()
      };
      session.tick(&press).expect("the tick runs");
      assert_eq!(flying_eyes(&session), 0, "not thrown at the {name}");
      let held = session.player.inventory.hand(Hand::Main);
      assert_eq!(held.map(|s| s.count), Some(1), "one eye went in: {name}");
      session
        .tick(&PlayerInput::default())
        .expect("the release tick runs");
    }
    session.close().expect("closes");
  }
}
