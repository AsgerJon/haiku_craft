//! The checks of R536, R668 and R669 that run the session: the vault of the
//! last reward room through the player's use of the block (design 15, T9),
//! the text of the lore signs when a chunk loads, what becomes of the vaults
//! and the signs of older land, and the thrown eye (design 6.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::rc::Rc;
use std::sync::Arc;

use haiku_audio::Audio;
use haiku_content::{
  BlockKind, BlockStateId, Content, ItemKind, PropertyKey, RockKind,
  WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, Direction, Rng, Vec3,
};
use haiku_gen::{
  PlanPoint, PointKind, StrongholdPlan, StrongholdSite, FORMER_VAULT,
};
use haiku_items::{BlockEntity, Hand, ItemStack, SignSide, SignText};
use haiku_mobs::EntityKind;
use haiku_player::{GameMode, PlayerInput};
use haiku_save::{LevelData, SaveLayout, StrongholdRecord, WorldSave};
use haiku_world::{
  Chunk, ChunkStatus, Clock, Difficulty, GameRules, SetBlockFlags, Weather,
};

use super::Session;
use crate::chunk_budget::ChunkBudget;
use crate::lore_text::LoreText;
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

/// A session with the vault of the nearest stronghold built as a block.
struct VaultRoom {
  /// The session.
  session: Session,
  /// The index of the stronghold.
  site: u32,
  /// The level of the vault.
  level: u8,
  /// The cell of the vault.
  at: BlockPos,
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
    end: haiku_save::EndRecord::default(),
    dream: haiku_save::DreamRecord::default(),
    world_type: haiku_world::WorldType::Normal,
    dragon: haiku_core::DragonRecord::default(),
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

/// The nearest stronghold to the origin, with a Vault block standing in its
/// vault cell and a floor three cells north of it.
fn vault_room(tag: &str) -> VaultRoom {
  let mut session = session_in(tag);
  let site = session.generator.stronghold_site_nearest(0, 0);
  let plan = session.generator.stronghold_plan(&site);
  let vaults: Vec<PlanPoint> =
    plan.points_of(PointKind::Vault).copied().collect();
  assert_eq!(vaults.len(), 1, "one vault, on the last level (R669)");
  let (level, at) = (vaults[0].level, vaults[0].pos);
  load_nine(&mut session, at.chunk());
  put(&mut session, at, BlockKind::Vault);
  put(&mut session, BlockPos::new(at.x, at.y - 2, at.z - 3), stone());
  VaultRoom {
    session,
    site: site.index,
    level,
    at,
  }
}

/// Puts the player three cells north of the vault at `vault`, on the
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

/// The stacks the vault of the stronghold `site` pays in `session`'s world.
fn owed(session: &Session, site: u32) -> Vec<ItemStack> {
  VaultTable::rewards(session.world.seed, site, Content::get())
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

/// A session that holds every chunk of the reward rooms of a five-level
/// site, as `Decorated` chunks, with its plan. The wall behind the signs is
/// there, and nothing else.
fn reward_rooms(tag: &str) -> (Session, Arc<StrongholdPlan>) {
  let mut session = session_in(tag);
  let (_, plan) = five_level_site(&session);
  let points: Vec<PlanPoint> = plan
    .points()
    .iter()
    .filter(|p| matches!(p.kind, PointKind::Lore | PointKind::Former))
    .copied()
    .collect();
  for point in &points {
    load_nine(&mut session, point.pos.chunk());
  }
  for sign in points.iter().filter(|p| p.kind == PointKind::Lore) {
    let wall = sign.pos.offset(Direction::South);
    load_nine(&mut session, wall.chunk());
    put(&mut session, wall, BlockKind::WardedDeepslateBricks);
  }
  (session, plan)
}

/// The wall signs of the lore, facing north, as the generator hangs them.
fn lore_state() -> BlockStateId {
  let blocks = &Content::get().blocks;
  let north = Direction::HORIZONTAL
    .iter()
    .position(|&d| d == Direction::North)
    .expect("north is a horizontal side");
  blocks.with_value(
    blocks.default_state(BlockKind::WoodWallSign(WoodType::DarkOak)),
    PropertyKey::HorizontalFacing,
    u8::try_from(north).expect("four sides fit u8"),
  )
}

/// `reward_rooms` with the signs of today, still without a text, and the
/// points of the signs.
fn lore_session(tag: &str) -> (Session, Vec<PlanPoint>) {
  let (mut session, plan) = reward_rooms(tag);
  let signs: Vec<PlanPoint> =
    plan.points_of(PointKind::Lore).copied().collect();
  assert_eq!(signs.len(), 10, "two signs on each of five levels");
  for sign in &signs {
    session
      .world
      .set_block(sign.pos, lore_state(), SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
  }
  (session, signs)
}

/// The one sign that a room of `level` had before R668: the first half of
/// the fragment on its front and the second on its back.
fn former_sign(level: u8) -> SignText {
  let mut text = SignText::default();
  let sides = [SignSide::Front, SignSide::Back];
  for (side, lines) in sides.into_iter().zip(LoreText::lines(level)) {
    for (i, line) in lines.iter().enumerate() {
      text.set_line(side, i, line);
    }
  }
  text
}

/// `reward_rooms` as land of before R668 has them, in `Full` chunks: a sign
/// that stands free on every level, and a vault on every one but the last.
/// Returns the points of the old things too.
fn old_rooms(
  tag: &str,
) -> (Session, Arc<StrongholdPlan>, Vec<PlanPoint>) {
  let (mut session, plan) = reward_rooms(tag);
  let former: Vec<PlanPoint> =
    plan.points_of(PointKind::Former).copied().collect();
  assert_eq!(former.len(), 9, "five signs and four vaults");
  for point in &former {
    if point.slot == FORMER_VAULT {
      put(&mut session, point.pos, BlockKind::Vault);
      continue;
    }
    let sign = BlockKind::WoodSign(WoodType::DarkOak);
    put(&mut session, point.pos, sign);
    let text = former_sign(point.level);
    session
      .block_entities
      .insert(point.pos, BlockEntity::Sign(Box::new(text)));
  }
  for pos in session.world.chunk_positions() {
    let chunk = session.world.chunk_mut(pos).expect("listed");
    chunk.status = ChunkStatus::Full;
  }
  (session, plan, former)
}

/// The kind of the block at `at`.
fn kind(session: &Session, at: BlockPos) -> BlockKind {
  let state = session.world.block(at).expect("the chunk is loaded");
  Content::get().blocks.kind_of(state)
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
  use haiku_gen::FORMER_SIGN;

  use super::*;

  #[test]
  fn r536_t9_the_vault_pays_with_the_credit_and_once() {
    let mut room = vault_room("pays");
    let (site, level, at) = (room.site, room.level, room.at);
    assert_eq!(level, 5, "behind the last wave of all (R669)");
    let want = owed(&room.session, site);
    assert_eq!(want.len(), 4, "three rare items and the totem");

    // No credit at all: shut, and nothing is paid.
    let lines = press_on(&mut room.session, at);
    assert!(lines.iter().any(|l| l.contains("stays shut")), "{lines:?}");
    assert!(pack(&room.session).is_empty());
    assert!(!room.session.level.strongholds.paid(site, level));

    // Neither the first two waves of the level nor all of the levels above
    // it open it.
    let record = &mut room.session.level.strongholds;
    record.grant(site, level, 0);
    record.grant(site, level, 1);
    for above in 1..level {
      record.grant(site, above, 2);
    }
    let lines = press_on(&mut room.session, at);
    assert!(lines.iter().any(|l| l.contains("stays shut")), "{lines:?}");
    assert!(pack(&room.session).is_empty());

    // The last wave opens it, and it pays what the table states.
    room.session.level.strongholds.grant(site, level, 2);
    let lines = press_on(&mut room.session, at);
    assert!(lines.iter().any(|l| l.contains("opens")), "{lines:?}");
    assert!(same_items(&pack(&room.session), &want));
    assert!(room.session.level.strongholds.paid(site, level));

    // Once: a second use pays nothing more and says so.
    let lines = press_on(&mut room.session, at);
    assert!(lines.iter().any(|l| l.contains("empty")), "{lines:?}");
    assert!(same_items(&pack(&room.session), &want));
    room.session.close().expect("closes");
  }

  #[test]
  fn r536_a_reward_that_does_not_fit_lies_at_the_vault() {
    let mut room = vault_room("spill");
    let (site, level, at) = (room.site, room.level, room.at);
    room.session.level.strongholds.grant(site, level, 2);
    let c = Content::get();
    let cobble = ItemStack::of(ItemKind::Block(stone()), 64, c);
    let mut filler = 0;
    let inventory = &mut room.session.player.inventory;
    while inventory.insert(cobble.clone(), c).is_none() {
      filler += 1;
      assert!(filler < 100, "the pack fills up");
    }
    let before = pack(&room.session).len();
    let lines = press_on(&mut room.session, at);
    assert!(lines.iter().any(|l| l.contains("pack is full")), "{lines:?}");
    assert_eq!(pack(&room.session).len(), before, "no slot was free");
    let want = owed(&room.session, site);
    let on_ground: Vec<ItemStack> = lying(&room.session)
      .into_iter()
      .filter(|s| s.def(c).kind != ItemKind::Block(stone()))
      .collect();
    assert!(same_items(&on_ground, &want), "{on_ground:?} vs {want:?}");
    assert!(room.session.level.strongholds.paid(site, level));
    room.session.close().expect("closes");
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
  fn r668_the_lore_signs_get_their_text_when_the_chunks_finish() {
    let (mut session, signs) = lore_session("lore_finish");
    assert!(sign_cells(&session).is_empty(), "no text yet");
    finish_all(&mut session);
    assert_eq!(sign_cells(&session).len(), 10);
    for sign in &signs {
      assert_eq!(session.world.block(sign.pos), Some(lore_state()));
      let Some(BlockEntity::Sign(text)) =
        session.block_entities.get(sign.pos)
      else {
        panic!("no sign text at {sign:?}");
      };
      assert_eq!(**text, LoreText::sign_text(sign.level, sign.slot));
      assert!(text.glows(SignSide::Front), "{sign:?}");
      let half = LoreText::lines(sign.level)[usize::from(sign.slot)];
      assert_eq!(text.line(SignSide::Front, 0), half[0]);
    }
    session.close().expect("closes");
  }

  #[test]
  fn r536_placing_the_lore_again_changes_nothing() {
    let (mut session, signs) = lore_session("lore_again");
    finish_all(&mut session);
    let first = sign_cells(&session);
    for _ in 0..3 {
      for sign in &signs {
        session.place_lore(sign.pos.chunk());
      }
    }
    assert_eq!(sign_cells(&session), first, "no text is written twice");
    // R686: one from before the colour and the wax gets both.
    let old = &signs[0];
    let now = LoreText::sign_text(old.level, old.slot);
    let mut text = SignText::default();
    for (i, line) in now.lines(SignSide::Front).iter().enumerate() {
      text.set_line(SignSide::Front, i, line);
    }
    text.set_glow(SignSide::Front, true);
    session.block_entities.remove(old.pos);
    session
      .block_entities
      .insert(old.pos, BlockEntity::Sign(Box::new(text)));
    session.place_lore(old.pos.chunk());
    assert_eq!(sign_cells(&session), first, "it is as the others");
    // A sign that a player wrote on keeps his text.
    let edited = signs[1].pos;
    let mut text = SignText::default();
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
    let broken = signs[2].pos;
    session
      .world
      .set_block(broken, BlockStateId::AIR, SetBlockFlags::RAW)
      .expect("loaded");
    session.block_entities.remove(broken);
    session.place_lore(broken.chunk());
    assert_eq!(session.world.block(broken), Some(BlockStateId::AIR));
    assert!(session.block_entities.get(broken).is_none());
    session.close().expect("closes");
  }

  #[test]
  fn r536_a_reloaded_chunk_keeps_its_signs_and_a_bare_one_gets_them() {
    // With and without the text at the time of the save.
    for (tag, finished) in [("lore_reload", true), ("lore_bare", false)] {
      let (mut session, signs) = lore_session(tag);
      if finished {
        finish_all(&mut session);
        assert_eq!(sign_cells(&session).len(), 10);
      }
      // Unload every chunk into the save queue and read them back.
      let all = session.world.chunk_positions();
      let records = session.capture_unloads(all);
      session.save.queue_unloaded(records);
      session.unloaded.clear();
      assert!(sign_cells(&session).is_empty(), "the signs left with them");
      for sign in &signs {
        let mut budget = ChunkBudget::unlimited();
        session
          .fill_missing(sign.pos.chunk(), 0, &mut budget)
          .expect("the chunk reads back");
      }
      assert_eq!(sign_cells(&session).len(), 10, "{tag}");
      for sign in &signs {
        let text = LoreText::sign_text(sign.level, sign.slot);
        assert_eq!(
          session.block_entities.get(sign.pos),
          Some(&BlockEntity::Sign(Box::new(text))),
          "{tag}: {sign:?}"
        );
      }
      session.close().expect("closes");
    }
  }

  #[test]
  fn r668_the_sign_of_an_older_room_moves_to_the_wall_and_glows() {
    let (mut session, plan, former) = old_rooms("old_signs");
    // Twice: the second time there is nothing left to do.
    for _ in 0..2 {
      session.mend_rewards(&plan);
      for point in former.iter().filter(|p| p.slot == FORMER_SIGN) {
        assert_eq!(kind(&session, point.pos), BlockKind::Air);
        assert!(session.block_entities.get(point.pos).is_none());
      }
      for sign in plan.points_of(PointKind::Lore) {
        assert_eq!(session.world.block(sign.pos), Some(lore_state()));
        let text = LoreText::sign_text(sign.level, sign.slot);
        assert_eq!(
          session.block_entities.get(sign.pos),
          Some(&BlockEntity::Sign(Box::new(text))),
          "{sign:?}"
        );
      }
    }
    session.close().expect("closes");
  }

  #[test]
  fn r668_a_sign_that_he_wrote_on_or_broke_stays_as_he_left_it() {
    let (mut session, plan, former) = old_rooms("old_own_signs");
    let signs: Vec<PlanPoint> =
      former.into_iter().filter(|p| p.slot == FORMER_SIGN).collect();
    let (written, broken, barred) = (signs[0], signs[1], signs[2]);
    let mut mine = former_sign(written.level);
    mine.set_line(SignSide::Front, 0, "mine");
    let mine = BlockEntity::Sign(Box::new(mine));
    session.block_entities.remove(written.pos);
    session.block_entities.insert(written.pos, mine.clone());
    session.block_entities.remove(broken.pos);
    put(&mut session, broken.pos, BlockKind::Air);
    // And one waits, since a block stands where it is to hang.
    let wall = plan
      .points_of(PointKind::Lore)
      .find(|p| p.level == barred.level)
      .expect("two signs on every level")
      .pos;
    put(&mut session, wall, stone());
    session.mend_rewards(&plan);
    assert_eq!(session.block_entities.get(written.pos), Some(&mine));
    let standing = BlockKind::WoodSign(WoodType::DarkOak);
    assert_eq!(kind(&session, written.pos), standing);
    assert_eq!(kind(&session, barred.pos), standing);
    for sign in plan.points_of(PointKind::Lore) {
      let there = session.block_entities.get(sign.pos).is_some();
      let left = [written.level, broken.level, barred.level];
      assert_eq!(there, !left.contains(&sign.level), "{sign:?}");
    }
    put(&mut session, wall, BlockKind::Air);
    session.mend_rewards(&plan);
    assert_eq!(kind(&session, barred.pos), BlockKind::Air, "it has moved");
    session.close().expect("closes");
  }

  #[test]
  fn r669_the_vaults_of_the_upper_levels_go_from_older_land() {
    let (mut session, plan, former) = old_rooms("old_vaults");
    let last = plan.points_of(PointKind::Vault).next().expect("one").pos;
    put(&mut session, last, BlockKind::Vault);
    let vaults: Vec<PlanPoint> =
      former.into_iter().filter(|p| p.slot == FORMER_VAULT).collect();
    // Until then it says and pays nothing, whatever he has beaten.
    let site = plan.site().index;
    let first = vaults[0];
    session.level.strongholds.grant(site, first.level, 2);
    session.use_vault(first.pos);
    assert!(pack(&session).is_empty());
    assert!(!session.level.strongholds.paid(site, first.level));
    session.mend_rewards(&plan);
    for vault in vaults {
      assert_eq!(kind(&session, vault.pos), BlockKind::Air, "{vault:?}");
    }
    assert_eq!(kind(&session, last), BlockKind::Vault, "the one reward");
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
