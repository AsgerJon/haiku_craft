//! How the stones of a chunk follow the story of the dragon
//! (docs/dragon_design.md, 7.3, 8.3, 11.2 and 15 D5; R644).
//!
//! ONE WAY FOR ALL LAND. New land, land that was saved before there was a
//! stage, a tower that fell while he was away, an island that is gone, and
//! the stage that `dragon reset` raises anew: `agree` compares what the
//! record says of a chunk (`DragonRecord::patch`) with where the story
//! stands, and brings the one after the other. It is asked before anybody
//! sees the chunk. Asked again it does nothing.
//!
//! HIS THINGS. A chunk in which something lay that is not of the plan when
//! the stage was raised is mixed. Nothing in it is written over, and when
//! the stage goes, only what the plan has there goes with it. Kinds of
//! blocks are compared and never states: lamps go out, rails join anew, and
//! barrels stand open.
//!
//! It knows no session and no world, so it is tested alone. The light is the
//! caller's.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, Content};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, DragonRecord, StonePatch, TowerLook,
  SECTION_SIZE, SECTION_VOLUME,
};
use haiku_gen::{StagePlan, TowerSite};
use haiku_world::{Chunk, ChunkStatus, Section};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What `agree` has done to a chunk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Agreement {
  /// The cells whose block it changed. One that was emptied and written
  /// anew is named twice.
  pub(crate) changed: Vec<BlockPos>,
  /// Whether it wrote the stage into the chunk. The containers of the plan
  /// in it have still to be filled.
  pub(crate) raised: bool,
  /// Whether it first took the old stage out, for `dragon reset`.
  pub(crate) anew: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Brings `chunk`, one of the End, into agreement with the story, and notes
/// in `record` what was done to it. Says which cells it has changed.
///
/// The rules, in their order:
///
/// 1. What the stage does not reach, and what was never raised once the
///    stage is gone, is left alone.
/// 2. While the stage stands it is raised: whole in a chunk that is bare
///    from section 9 up, else into every cell of air.
/// 3. A tower that has fallen further than the chunk shows falls here too.
/// 4. When the stage is gone it is razed, once.
/// 5. A chunk with the mark `ANEW` is razed, and then raised.
///
/// A chunk that is not `Full` yet comes from the generator, or from a file
/// that was never raised. Its blocks are trusted there and not the record: a
/// damaged chunk is made anew while the record still says that it was raised
/// (section 11.2 of the design).
///
/// # Panics
///
/// When the chunk has not the 20 sections of the End.
pub(crate) fn agree(
  plan: &StagePlan,
  record: &mut DragonRecord,
  chunk: &mut Chunk,
  c: &Content,
) -> Agreement {
  let pos = chunk.pos;
  let patch = record.patch(pos);
  let mut told = Agreement::default();
  let stands = record.stage_stands();
  if !stands && patch == StonePatch::default() {
    return told;
  }
  let count = DimensionHeights::END.section_count();
  assert_eq!(chunk.section_count(), count, "{pos:?} is no chunk of the End");
  let anew = patch.has(StonePatch::ANEW);
  let there =
    patch.has(StonePatch::RAISED) && !patch.has(StonePatch::RAZED);
  if there && (anew || !stands) {
    let mixed = patch.has(StonePatch::MIXED);
    told.changed = empty(plan, chunk, StagePlan::LID, mixed, c);
    told.anew = anew && stands;
  }
  if !stands {
    let razed = if there { StonePatch::RAZED } else { 0 };
    let kept = patch.0 & !StonePatch::ANEW;
    record.set_patch(pos, StonePatch(kept | razed));
    return told;
  }
  let tower = plan.tower_of(pos);
  let look =
    tower.map_or(TowerLook::default(), |tower| record.towers[tower].look());
  let bare = chunk.is_bare_in(StagePlan::LID..=count - 1);
  let lost = chunk.status != ChunkStatus::Full && bare;
  if there && !anew && !lost {
    let from = patch.look();
    let to = further(from, look);
    if let Some(tower) = tower.filter(|_| to != from) {
      let mixed = patch.has(StonePatch::MIXED);
      let site = plan.tower(tower);
      told.changed = strike(plan, &site, chunk, (from, to), mixed, c);
      record.set_patch(pos, patch.with_look(to));
    }
    return told;
  }
  let gates = (record.old_way == Some(true), record.knew_house);
  let Some(lid) = plan.lid(pos, look, gates, c) else {
    record.set_patch(pos, StonePatch::default());
    return told;
  };
  let (cells, mixed) = raise(plan, chunk, lid, c);
  told.changed.extend(cells);
  told.raised = true;
  let mark = if mixed { StonePatch::MIXED } else { 0 };
  let raised = StonePatch(StonePatch::RAISED | mark);
  record.set_patch(pos, raised.with_look(look));
  told
}

/// The look of a tower that has fallen as far as either of the two says. No
/// tower rises again but by `dragon reset`.
pub(crate) fn further(a: TowerLook, b: TowerLook) -> TowerLook {
  TowerLook {
    blown: a.blown || b.blown,
    struck: a.struck | b.struck,
  }
}

/// Writes `lid` into the sections of `chunk` from `StagePlan::LID` up: whole
/// where all of them are bare, and else into every cell of air. Returns the
/// cells that it wrote, and whether something lies there that the plan has
/// in none of its looks.
fn raise(
  plan: &StagePlan,
  chunk: &mut Chunk,
  lid: Vec<Section>,
  c: &Content,
) -> (Vec<BlockPos>, bool) {
  let pos = chunk.pos;
  let last = chunk.section_count() - 1;
  let mut changed = Vec::new();
  if chunk.is_bare_in(StagePlan::LID..=last) {
    for (si, section) in (StagePlan::LID..).zip(&lid) {
      let states = section.states().into_iter().flatten().enumerate();
      let full = states.filter(|(_, state)| **state != BlockStateId::AIR);
      changed.extend(full.map(|(i, _)| cell_at(pos, si, i)));
    }
    if !changed.is_empty() {
      chunk.put_lid(StagePlan::LID, lid, c);
    }
    return (changed, false);
  }
  let mut mixed = false;
  for (si, section) in (StagePlan::LID..).zip(&lid) {
    for i in 0..SECTION_VOLUME {
      let (want, now) = (section.get(i), chunk.section(si).get(i));
      let at = cell_at(pos, si, i);
      if now != BlockStateId::AIR {
        mixed = mixed || !plan.owns(at, c.blocks.kind_of(now));
      } else if want != BlockStateId::AIR {
        write(chunk, at, want, c);
        changed.push(at);
      }
    }
  }
  (changed, mixed)
}

/// Has the tower at `site` fall in `chunk` from the first of `looks` to the
/// second, and returns the cells that changed. All over 40 layers up goes at
/// once with the blast, in a `mixed` chunk but for what is not of the plan.
/// Below that a cell changes only where it still holds the kind of block
/// that the plan had there.
fn strike(
  plan: &StagePlan,
  site: &TowerSite,
  chunk: &mut Chunk,
  looks: (TowerLook, TowerLook),
  mixed: bool,
  c: &Content,
) -> Vec<BlockPos> {
  let (from, to) = looks;
  let pos = chunk.pos;
  let top = *TowerSite::TOP.start();
  // The rubble lies in the chunks round the tower too, and nothing falls
  // there: what he has built high up beside it stays.
  let falls = to.blown && !from.blown && site.chunks().contains(&pos);
  let mut changed = if falls {
    empty(plan, chunk, top, mixed, c)
  } else {
    Vec::new()
  };
  let over = cell_at(pos, top, 0).y;
  for (at, was, is) in plan.changes(pos, from, to, c) {
    if falls && at.y >= over {
      continue;
    }
    let now = block_of(chunk, at);
    let same = c.blocks.kind_of(now) == c.blocks.kind_of(was);
    if same && now != is {
      write(chunk, at, is, c);
      changed.push(at);
    }
  }
  changed
}

/// Empties the sections of `chunk` from `from` up, in a `mixed` chunk but
/// for the cells that hold what the plan has there in none of its looks.
/// Returns the cells that it emptied.
fn empty(
  plan: &StagePlan,
  chunk: &mut Chunk,
  from: usize,
  mixed: bool,
  c: &Content,
) -> Vec<BlockPos> {
  let mut changed = Vec::new();
  let mut left = Vec::new();
  for si in from..chunk.section_count() {
    let mut kept = Section::empty(0);
    let states = chunk.section(si).states().into_iter().flatten();
    for (i, &state) in states.enumerate() {
      if state == BlockStateId::AIR {
        continue;
      }
      let at = cell_at(chunk.pos, si, i);
      if mixed && !plan.owns(at, c.blocks.kind_of(state)) {
        kept.set(i, state, c);
      } else {
        changed.push(at);
      }
    }
    left.push(kept);
  }
  if !changed.is_empty() {
    chunk.put_lid(from, left, c);
  }
  changed
}

/// The cell `i` of the section `si` of a chunk of the End at `pos`.
pub(crate) fn cell_at(pos: ChunkPos, si: usize, i: usize) -> BlockPos {
  let low = DimensionHeights::END.min_y + si as i32 * SECTION_SIZE;
  let (lx, lz) = ((i & 15) as u8, ((i >> 4) & 15) as u8);
  pos.block(lx, low + (i >> 8) as i32, lz)
}

/// The column of `at`, a cell of the chunk at `pos`, in that chunk.
fn column_in(pos: ChunkPos, at: BlockPos) -> (u8, u8) {
  let (lx, lz) = (at.x - pos.min_block_x(), at.z - pos.min_block_z());
  (lx as u8, lz as u8)
}

/// The state in `at`, a cell of `chunk`.
fn block_of(chunk: &Chunk, at: BlockPos) -> BlockStateId {
  let (lx, lz) = column_in(chunk.pos, at);
  chunk.block(lx, at.y, lz)
}

/// Writes `state` into `at`, a cell of `chunk`.
fn write(chunk: &mut Chunk, at: BlockPos, state: BlockStateId, c: &Content) {
  let (lx, lz) = column_in(chunk.pos, at);
  chunk.set_raw(lx, at.y, lz, state, c);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, PropertyKey, RockKind};
  use haiku_core::{
    DragonAct, EndGate, PosMap, PosSet, Tower, TowerStage,
  };

  use super::*;

  /// The seed of the world whose stage is raised here.
  const SEED: i64 = 5;

  /// The layer from which on all belongs to the stage.
  const LOW: i32 = 144;

  /// The looks that a tower goes through, and one that no blow has begun.
  const LOOKS: [TowerLook; 4] = [
    TowerLook {
      blown: false,
      struck: 0,
    },
    TowerLook {
      blown: true,
      struck: 0,
    },
    TowerLook {
      blown: true,
      struck: 0b01_0011,
    },
    TowerLook::RUIN,
  ];

  /// The stage, and the catalog.
  fn stage() -> (StagePlan, &'static Content) {
    (StagePlan::of_seed(SEED), Content::get())
  }

  /// A record in `act`, all of whose towers look as `look` says, in a world
  /// that has both old gates.
  fn story(act: DragonAct, look: TowerLook) -> DragonRecord {
    let stage = match look {
      TowerLook { blown: false, .. } => TowerStage::Whole,
      TowerLook::RUIN => TowerStage::Down,
      _ => TowerStage::Torn,
    };
    let tower = Tower {
      stage,
      clock: 0,
      struck: look.struck,
    };
    DragonRecord {
      act,
      towers: [tower; 4],
      old_way: Some(true),
      knew_house: true,
      ..DragonRecord::default()
    }
  }

  /// `record` in another act and with other towers, with its stones.
  fn goes_on(
    record: &DragonRecord,
    act: DragonAct,
    look: TowerLook,
  ) -> DragonRecord {
    DragonRecord {
      stones: record.stones.clone(),
      ..story(act, look)
    }
  }

  /// A chunk of the End with nothing in it.
  fn land(pos: ChunkPos, status: ChunkStatus) -> Chunk {
    let mut chunk = Chunk::new(pos, DimensionHeights::END);
    chunk.status = status;
    chunk
  }

  /// The four chunks of the Stack, which has a barrel in it, one that only
  /// its rubble reaches, that of the gates, and one of bare rock.
  fn places(plan: &StagePlan) -> Vec<ChunkPos> {
    let site = plan.tower(3);
    let near = site.chunks();
    let mut out = near.to_vec();
    let beside = ChunkPos::new(near[0].x - 1, near[1].z);
    assert_eq!(plan.tower_of(beside), Some(3), "its rubble lies there");
    out.push(beside);
    let gate = plan.gate(EndGate::Old)[4].chunk();
    out.push(gate);
    out.push(plan.middle().chunk());
    out
  }

  /// The states of `chunk` from the lowest layer of the stage up.
  fn stones(chunk: &Chunk) -> Vec<(BlockPos, BlockStateId)> {
    let mut out = Vec::new();
    for si in StagePlan::LID..chunk.section_count() {
      let states = chunk.section(si).states().into_iter().flatten();
      for (i, &state) in states.enumerate() {
        if state != BlockStateId::AIR {
          out.push((cell_at(chunk.pos, si, i), state));
        }
      }
    }
    out
  }

  /// What the plan has at `pos` for a tower that looks as `look` says.
  fn planned(
    plan: &StagePlan,
    pos: ChunkPos,
    look: TowerLook,
    c: &Content,
  ) -> Vec<(BlockPos, BlockStateId)> {
    let lid = plan.lid(pos, look, (true, true), c).expect("it is reached");
    let mut chunk = land(pos, ChunkStatus::Full);
    chunk.put_lid(StagePlan::LID, lid, c);
    stones(&chunk)
  }

  /// A block that no plan of ours has, for what is his.
  fn his(c: &Content) -> BlockStateId {
    c.blocks.default_state(BlockKind::Rock(RockKind::Cobblestone))
  }

  /// Puts out every lamp and opens every barrel in `chunk`, as time and a
  /// player do.
  fn age(chunk: &mut Chunk, c: &Content) {
    for (at, state) in stones(chunk) {
      for (key, value) in [(PropertyKey::Lit, 0), (PropertyKey::Open, 1)] {
        if c.blocks.value(state, key).is_some() {
          let other = c.blocks.with_value(state, key, value);
          write(chunk, at, other, c);
        }
      }
    }
  }

  #[test]
  fn r644_the_stage_is_raised_alike_in_new_land_and_in_old() {
    let (plan, c) = stage();
    for pos in places(&plan) {
      for look in LOOKS {
        let want = planned(&plan, pos, look, c);
        for status in [ChunkStatus::Full, ChunkStatus::Decorated] {
          let mut record = story(DragonAct::Circling, look);
          let mut chunk = land(pos, status);
          let told = agree(&plan, &mut record, &mut chunk, c);
          assert!(told.raised && !told.anew);
          assert_eq!(stones(&chunk), want, "{pos:?} {look:?} {status:?}");
          let cells: Vec<BlockPos> =
            want.iter().map(|(at, _)| *at).collect();
          assert_eq!(told.changed, cells, "each cell is named");
          let patch = record.patch(pos);
          let own = plan.tower_of(pos).map_or(LOOKS[0], |_| look);
          assert_eq!(patch.look(), own);
          assert!(patch.has(StonePatch::RAISED));
          assert!(!patch.has(StonePatch::MIXED));
          assert!(chunk.dirty, "it has to be saved");
          assert_eq!(chunk.status, status, "that is the caller's");
        }
      }
    }
  }

  #[test]
  fn r644_to_agree_twice_is_to_agree_once() {
    let (plan, c) = stage();
    let acts = [
      DragonAct::Unmet,
      DragonAct::Circling,
      DragonAct::Angry,
      DragonAct::Falling,
      DragonAct::Gone,
    ];
    let states: Vec<(DragonAct, TowerLook)> = acts
      .into_iter()
      .flat_map(|act| LOOKS.map(|look| (act, look)))
      .collect();
    let site = plan.tower(3);
    let pos = site.chunks()[3];
    let foreign = cell_at(pos, 16, 77);
    for (from, status, mixed) in [
      (0, ChunkStatus::Full, false),
      (7, ChunkStatus::Decorated, false),
      (11, ChunkStatus::Full, true),
    ] {
      // Every state to begin with, from another one on in each round.
      let begins = states.iter().enumerate().skip(from).step_by(3);
      for (n, &(act, look)) in begins {
        let mut first = story(act, look);
        let mut begun = land(pos, status);
        if mixed {
          write(&mut begun, foreign, his(c), c);
        }
        agree(&plan, &mut first, &mut begun, c);
        for &(next, then) in &states {
          let mut record = goes_on(&first, next, then);
          let mut chunk = begun.clone();
          agree(&plan, &mut record, &mut chunk, c);
          let (kept, block) = (record.clone(), chunk.clone());
          let told = agree(&plan, &mut record, &mut chunk, c);
          let what = format!("{n}: {act:?} {look:?} to {next:?} {then:?}");
          assert_eq!(told, Agreement::default(), "{what}");
          assert_eq!(record, kept, "{what}");
          assert!(chunk == block, "{what}: a block has changed");
          if mixed {
            assert_eq!(block_of(&chunk, foreign), his(c), "{what}");
          }
        }
      }
    }
  }

  #[test]
  fn r644_a_tower_falls_step_by_step_or_all_at_once() {
    let (plan, c) = stage();
    for pos in places(&plan) {
      for way in [&LOOKS[..], &[LOOKS[0], LOOKS[2]], &[LOOKS[0], LOOKS[3]]] {
        let mut record = story(DragonAct::Circling, way[0]);
        let mut chunk = land(pos, ChunkStatus::Full);
        agree(&plan, &mut record, &mut chunk, c);
        for &look in &way[1..] {
          let before = stones(&chunk);
          record = goes_on(&record, DragonAct::Circling, look);
          let told = agree(&plan, &mut record, &mut chunk, c);
          let now = stones(&chunk);
          assert_eq!(now, planned(&plan, pos, look, c), "{pos:?} {look:?}");
          assert!(!told.raised && !told.anew);
          assert_eq!(told.changed.is_empty(), before == now);
          let after: PosMap<BlockPos, BlockStateId> =
            now.into_iter().collect();
          let named: PosSet<BlockPos> = told.changed.into_iter().collect();
          for (at, state) in &before {
            let kept = after.get(at) == Some(state);
            assert!(kept || named.contains(at), "{at:?} went unsaid");
          }
        }
      }
    }
  }

  #[test]
  fn r644_dead_lamps_open_barrels_and_dug_walls_leave_nothing_behind() {
    let (plan, c) = stage();
    for mixed in [false, true] {
      let mut found = 0;
      for pos in plan.tower(3).chunks() {
        let mut record = story(DragonAct::Circling, LOOKS[0]);
        let mut chunk = land(pos, ChunkStatus::Full);
        let foreign = cell_at(pos, 16, 77);
        if mixed {
          write(&mut chunk, foreign, his(c), c);
        }
        agree(&plan, &mut record, &mut chunk, c);
        assert_eq!(record.patch(pos).has(StonePatch::MIXED), mixed);
        let new = stones(&chunk);
        age(&mut chunk, c);
        let old = stones(&chunk);
        found += new.iter().zip(&old).filter(|(a, b)| a != b).count();
        // He digs a hole into the wall, high up and low down.
        let wall = |low: i32, high: i32| {
          let kind = BlockKind::Rock(RockKind::PurpurBlock);
          let mut cells = old.iter().filter(|(at, state)| {
            (low..high).contains(&at.y) && c.blocks.kind_of(*state) == kind
          });
          cells.next().expect("the tower has a wall").0
        };
        for hole in [wall(205, 230), wall(250, 300)] {
          write(&mut chunk, hole, BlockStateId::AIR, c);
        }
        for look in [LOOKS[1], TowerLook::RUIN] {
          record = goes_on(&record, DragonAct::Circling, look);
          agree(&plan, &mut record, &mut chunk, c);
        }
        let mut want: PosMap<BlockPos, BlockStateId> =
          planned(&plan, pos, TowerLook::RUIN, c).into_iter().collect();
        if mixed {
          want.insert(foreign, his(c));
        }
        let now = stones(&chunk);
        for (at, state) in &now {
          assert_eq!(want.get(at), Some(state), "{at:?} hangs there");
        }
        // The ruin may have had the stone that he dug out of the low wall.
        assert!(want.len() - now.len() <= 1, "{pos:?}");
      }
      assert!(found >= 6, "five lamps and a barrel, but {found}");
    }
  }

  #[test]
  fn r644_what_he_built_in_a_tower_stays_below_and_goes_with_the_top() {
    let (plan, c) = stage();
    let pos = plan.tower(3).chunks()[3];
    let (low, high) = (cell_at(pos, 13, 5), cell_at(pos, 17, 5));
    let mut record = story(DragonAct::Circling, LOOKS[0]);
    let mut chunk = land(pos, ChunkStatus::Full);
    agree(&plan, &mut record, &mut chunk, c);
    for at in [low, high] {
      write(&mut chunk, at, his(c), c);
    }
    record = goes_on(&record, DragonAct::Circling, TowerLook::RUIN);
    let told = agree(&plan, &mut record, &mut chunk, c);
    assert_eq!(block_of(&chunk, low), his(c), "it is his");
    assert_eq!(block_of(&chunk, high), BlockStateId::AIR);
    assert!(told.changed.contains(&high) && !told.changed.contains(&low));
    // Over the rubble beside the tower nothing falls.
    let beside = places(&plan)[4];
    let mut record = story(DragonAct::Circling, LOOKS[0]);
    let mut chunk = land(beside, ChunkStatus::Full);
    agree(&plan, &mut record, &mut chunk, c);
    let high = cell_at(beside, 17, 5);
    write(&mut chunk, high, his(c), c);
    record = goes_on(&record, DragonAct::Circling, TowerLook::RUIN);
    agree(&plan, &mut record, &mut chunk, c);
    assert_eq!(block_of(&chunk, high), his(c));
  }

  #[test]
  fn r644_a_mixed_chunk_keeps_every_block_of_his() {
    let (plan, c) = stage();
    for pos in places(&plan) {
      // In the rock, in the air over it, in the highest layer, and far under
      // the stage.
      let cells = [
        cell_at(pos, 12, 5 << 8),
        cell_at(pos, 14, (9 << 8) + 200),
        cell_at(pos, 19, (15 << 8) + 3),
        cell_at(pos, 4, 8 << 8),
      ];
      let mut chunk = land(pos, ChunkStatus::Full);
      for at in cells {
        write(&mut chunk, at, his(c), c);
      }
      let mut record = story(DragonAct::Unmet, LOOKS[0]);
      agree(&plan, &mut record, &mut chunk, c);
      assert!(record.patch(pos).has(StonePatch::MIXED), "{pos:?}");
      let stand = |chunk: &Chunk| {
        cells.iter().all(|at| block_of(chunk, *at) == his(c))
      };
      assert!(stand(&chunk), "nothing of his is written over");
      let more = stones(&chunk).len();
      assert!(more >= planned(&plan, pos, LOOKS[0], c).len());
      record = goes_on(&record, DragonAct::Falling, LOOKS[3]);
      let told = agree(&plan, &mut record, &mut chunk, c);
      assert!(stand(&chunk), "{pos:?}");
      let left: Vec<BlockPos> =
        stones(&chunk).into_iter().map(|(at, _)| at).collect();
      assert_eq!(left.len(), 3, "only his are left: {left:?}");
      assert!(told.changed.iter().all(|at| !cells.contains(at)));
      assert!(told.changed.iter().all(|at| at.y >= LOW));
      assert!(record.patch(pos).has(StonePatch::RAZED));
    }
  }

  #[test]
  fn r644_what_he_built_on_the_island_goes_with_it() {
    let (plan, c) = stage();
    let pos = plan.middle().chunk();
    let mut record = story(DragonAct::Circling, LOOKS[0]);
    let mut chunk = land(pos, ChunkStatus::Full);
    agree(&plan, &mut record, &mut chunk, c);
    let house = cell_at(pos, 12, (12 << 8) + 40);
    write(&mut chunk, house, his(c), c);
    record = goes_on(&record, DragonAct::Falling, LOOKS[3]);
    let told = agree(&plan, &mut record, &mut chunk, c);
    assert!(stones(&chunk).is_empty());
    assert!(told.changed.contains(&house));
  }

  #[test]
  fn r644_reset_raises_the_stage_anew_and_leaves_no_rubble() {
    let (plan, c) = stage();
    for pos in places(&plan) {
      let mut record = story(DragonAct::Circling, LOOKS[0]);
      let mut chunk = land(pos, ChunkStatus::Full);
      agree(&plan, &mut record, &mut chunk, c);
      for round in 0..2 {
        // Every tower comes down, he resets the story, and the island goes.
        for look in [LOOKS[1], LOOKS[2], LOOKS[3]] {
          record = goes_on(&record, DragonAct::Circling, look);
          agree(&plan, &mut record, &mut chunk, c);
        }
        record = goes_on(&record, DragonAct::Unmet, LOOKS[0]);
        for (_, patch) in &mut record.stones {
          patch.0 |= StonePatch::ANEW;
        }
        let told = agree(&plan, &mut record, &mut chunk, c);
        assert!(told.raised && told.anew, "{round}");
        assert_eq!(stones(&chunk), planned(&plan, pos, LOOKS[0], c));
        let patch = record.patch(pos);
        assert!(!patch.has(StonePatch::ANEW), "once is enough");
        assert!(!patch.has(StonePatch::MIXED), "rubble is not his");
        record = goes_on(&record, DragonAct::Falling, LOOKS[3]);
        agree(&plan, &mut record, &mut chunk, c);
        assert!(stones(&chunk).is_empty(), "{pos:?} in round {round}");
        // And the story begins once more, on land that was razed.
        record = goes_on(&record, DragonAct::Unmet, LOOKS[0]);
        for (_, patch) in &mut record.stones {
          patch.0 |= StonePatch::ANEW;
        }
        let told = agree(&plan, &mut record, &mut chunk, c);
        assert!(told.raised && !told.anew, "there was nothing to raze");
      }
    }
  }

  #[test]
  fn r644_a_reset_that_the_wreck_overtakes_leaves_nothing() {
    let (plan, c) = stage();
    let pos = plan.tower(3).chunks()[0];
    let mut record = story(DragonAct::Circling, LOOKS[0]);
    let mut chunk = land(pos, ChunkStatus::Full);
    agree(&plan, &mut record, &mut chunk, c);
    record = goes_on(&record, DragonAct::Falling, LOOKS[3]);
    for (_, patch) in &mut record.stones {
      patch.0 |= StonePatch::ANEW;
    }
    let told = agree(&plan, &mut record, &mut chunk, c);
    assert!(!told.raised && !told.anew);
    assert!(stones(&chunk).is_empty());
    let patch = record.patch(pos);
    assert!(patch.has(StonePatch::RAZED) && !patch.has(StonePatch::ANEW));
  }

  #[test]
  fn r644_land_that_was_never_raised_is_left_alone_for_ever() {
    let (plan, c) = stage();
    for pos in places(&plan) {
      let mut chunk = land(pos, ChunkStatus::Full);
      write(&mut chunk, cell_at(pos, 12, 900), his(c), c);
      let before = chunk.clone();
      let mut record = story(DragonAct::Gone, LOOKS[3]);
      let told = agree(&plan, &mut record, &mut chunk, c);
      assert_eq!(told, Agreement::default());
      assert_eq!(chunk, before);
      assert!(record.stones.is_empty(), "nothing is noted of it");
    }
    // Nor does anybody touch what lies beside the stage while it stands.
    let far = ChunkPos::new(plan.middle().chunk().x + 40, 0);
    let mut chunk = land(far, ChunkStatus::Full);
    let mut record = story(DragonAct::Circling, LOOKS[0]);
    let told = agree(&plan, &mut record, &mut chunk, c);
    assert_eq!(told, Agreement::default());
    assert!(record.stones.is_empty() && !chunk.dirty);
  }

  #[test]
  fn r644_a_damaged_chunk_is_raised_again_and_a_dug_one_is_not() {
    let (plan, c) = stage();
    let pos = plan.tower(3).chunks()[2];
    let mut record = story(DragonAct::Circling, LOOKS[1]);
    agree(&plan, &mut record, &mut land(pos, ChunkStatus::Full), c);
    let raised = record.clone();
    // It was set aside, and the generator has made it anew.
    let mut chunk = land(pos, ChunkStatus::Decorated);
    let told = agree(&plan, &mut record, &mut chunk, c);
    assert!(told.raised);
    assert_eq!(stones(&chunk), planned(&plan, pos, LOOKS[1], c));
    assert_eq!(record, raised);
    // One of the files that somebody has dug out stays as he left it.
    let mut chunk = land(pos, ChunkStatus::Full);
    let told = agree(&plan, &mut record, &mut chunk, c);
    assert_eq!(told, Agreement::default());
    assert!(stones(&chunk).is_empty());
  }

  #[test]
  fn r644_a_chunk_that_is_newer_than_the_level_is_known_again() {
    // The chunks of a save are written before its level. After a crash
    // between the two the stage stands and the record knows nothing of it.
    let (plan, c) = stage();
    for pos in places(&plan) {
      let mut record = story(DragonAct::Unmet, LOOKS[0]);
      let mut chunk = land(pos, ChunkStatus::Full);
      agree(&plan, &mut record, &mut chunk, c);
      let mut old = story(DragonAct::Unmet, LOOKS[0]);
      let before = chunk.clone();
      let told = agree(&plan, &mut old, &mut chunk, c);
      assert!(told.changed.is_empty(), "{pos:?}");
      assert_eq!(chunk, before);
      assert_eq!(old, record, "and it is not mixed");
    }
  }
}
