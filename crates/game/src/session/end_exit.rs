//! The exit of the End: its cells are written by the generator, and
//! written again here into chunks that were saved before they existed
//! (R538), or while the portal lay on the floor and not in it (R673). The
//! causeway from the arrival platform to the island is kept
//! the same way, chunk by chunk (R549).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId};
use haiku_core::{BlockPos, ChunkPos, DimensionId};
use haiku_gen::{EndCauseway, EndExit};
use haiku_world::{ChunkStatus, SetBlockFlags};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks between two looks at the exit. APPROX: one second.
const PERIOD: u64 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: in the End, keeps the causeway from the arrival platform
  /// to the island (R549), and makes the exit portal stand when the four
  /// chunks it lies in are `Full` and its middle cell is not an End
  /// Portal (R538).
  ///
  /// New chunks have both from generation. A chunk saved by an older
  /// version has the plain island, so the first time such a chunk is
  /// loaded they are written into it, with the same cells the generator
  /// writes (`EndExit`, `EndCauseway`); the saved chunk then keeps them.
  /// A cell of the exit that a player changed is not looked at: the
  /// portal cells and the bedrock cannot be broken, so a missing middle
  /// cell means a chunk of the old kind. APPROX: R538 gives no rule for
  /// old chunks. One from before R673 has bedrock there, and its portal one
  /// layer higher, which goes.
  ///
  /// The causeway is looked at every tick, not once a second: this step
  /// runs after the chunks of the tick are loaded and before the player
  /// moves, so a chunk has its part of the causeway before a walker can
  /// step into it (APPROX, R549).
  pub(super) fn tick_end_exit(&mut self) {
    if self.dimension != DimensionId::End {
      return;
    }
    self.ensure_end_causeway();
    if !self.world.game_time.is_multiple_of(PERIOD) {
      return;
    }
    self.ensure_end_exit();
  }

  /// Writes the exit into the End now, when its chunks are `Full` and it
  /// is missing. Returns how many cells it wrote.
  pub(crate) fn ensure_end_exit(&mut self) -> u32 {
    let centre = EndExit::centre();
    let mut chunks: Vec<ChunkPos> = Vec::new();
    for p in EndExit::bedrock_cells()
      .into_iter()
      .chain(EndExit::portal_cells())
    {
      if !chunks.contains(&p.chunk()) {
        chunks.push(p.chunk());
      }
    }
    let loaded = chunks.iter().all(|c| {
      self
        .world
        .chunk(*c)
        .is_some_and(|ch| ch.status == ChunkStatus::Full)
    });
    if !loaded || self.is_end_portal(centre) {
      return 0;
    }
    let b = &self.world.content().blocks;
    let bedrock = b.default_state(BlockKind::Bedrock);
    let portal = b.default_state(BlockKind::EndPortal);
    let mut written = 0;
    let cells = EndExit::bedrock_cells()
      .into_iter()
      .map(|p| (p, bedrock))
      .chain(EndExit::portal_cells().into_iter().map(|p| (p, portal)));
    for (p, state) in cells {
      self
        .world
        .set_block(p, state, SetBlockFlags::DEFAULT)
        .unwrap_or_else(|e| panic!("a loaded cell {p:?} refused: {e:?}"));
      written += 1;
    }
    for p in EndExit::cells_over() {
      if self.is_end_portal(p) {
        self
          .world
          .set_block(p, BlockStateId::AIR, SetBlockFlags::DEFAULT)
          .unwrap_or_else(|e| panic!("a loaded cell {p:?} refused: {e:?}"));
        written += 1;
      }
    }
    written
  }

  /// Whether the cell holds an End Portal.
  fn is_end_portal(&self, p: BlockPos) -> bool {
    let content = self.world.content();
    let kind = self.world.block(p).map(|s| content.blocks.kind_of(s));
    kind == Some(BlockKind::EndPortal)
  }

  /// Writes the causeway of the End into each loaded chunk that lacks
  /// its part, now (R549). Returns how many cells it changed.
  ///
  /// Each chunk is taken alone: a chunk that is not loaded waits, and
  /// the parts join, since every cell depends on the structure only. A
  /// chunk whose keystone stands is not written, so a cell that a player
  /// changed on the causeway stays as he left it; the keystone cannot be
  /// broken in survival, so a missing one means a chunk of the old kind.
  /// The one write into such a chunk replaces whatever stands in its
  /// cells. APPROX: no document gives a rule for old chunks.
  ///
  /// # Panics
  ///
  /// When the session is not in the End.
  pub(crate) fn ensure_end_causeway(&mut self) -> u32 {
    assert_eq!(
      self.dimension,
      DimensionId::End,
      "the causeway belongs to the End"
    );
    let mut changed = 0;
    for key in EndCauseway::keystones() {
      let chunk = key.chunk();
      if self.world.chunk(chunk).is_none() || self.holds_keystone(key) {
        continue;
      }
      changed += self.write_causeway_chunk(chunk);
    }
    changed
  }

  /// Writes the cells of the causeway that lie in the loaded chunk
  /// `chunk`, with light and neighbour work when the chunk is `Full`
  /// and without when its first light is still to be made (APPROX, R549:
  /// as the lore signs of R536 are written into a chunk read from the
  /// save). Returns how many cells it changed.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  fn write_causeway_chunk(&mut self, chunk: ChunkPos) -> u32 {
    let flags = if self.is_full(chunk) {
      SetBlockFlags::DEFAULT
    } else {
      SetBlockFlags::RAW
    };
    let blocks = &self.world.content().blocks;
    let mut changed = 0;
    for (p, kind) in EndCauseway::cells() {
      if p.chunk() != chunk {
        continue;
      }
      let state = blocks.default_state(kind);
      if self.world.block(p) == Some(state) {
        continue;
      }
      self
        .world
        .set_block(p, state, flags)
        .unwrap_or_else(|e| panic!("a loaded cell {p:?} refused: {e:?}"));
      changed += 1;
    }
    changed
  }

  /// Whether the cell holds the keystone block of the causeway.
  fn holds_keystone(&self, p: BlockPos) -> bool {
    let content = self.world.content();
    let kind = self.world.block(p).map(|s| content.blocks.kind_of(s));
    kind == Some(EndCauseway::KEYSTONE)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::thread;
  use std::time::Duration;

  use haiku_core::{Axis, Vec3};
  use haiku_player::PlayerInput;
  use haiku_world::SetBlockFlags;

  use super::super::stronghold_fixture::{
    go, is_kind, open, reopen, run, run_until, scratch, wait_ring,
  };
  use super::*;
  use crate::arrival::{Arrival, Landing};

  /// The most ticks a walk from the platform to the exit may take. The
  /// way is about 100 cells at about 0.22 cells a tick, so under 500
  /// ticks; the rest is room for chunks that load on the way.
  const WALK_TICKS: u32 = 6000;

  /// A cell beside the exit, outside its pillars, where a walker stands.
  fn beside() -> Vec3 {
    let at = EndExit::centre();
    let floor = f64::from(at.y + 1);
    Vec3::new(f64::from(at.x) + 3.5, floor, f64::from(at.z) + 3.5)
  }

  #[test]
  fn r538_the_end_has_an_exit_that_leaves_it() {
    let dir = scratch("end_exit");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    go(&mut session, beside());
    for p in EndExit::portal_cells() {
      assert!(is_kind(&session, p, BlockKind::EndPortal), "{p:?}");
    }
    for p in EndExit::bedrock_cells() {
      assert!(is_kind(&session, p, BlockKind::Bedrock), "{p:?}");
    }
    // He walks in from the side: the stone of the island beside it is as
    // high as the frame, and the cells above the frame are open.
    let at = EndExit::centre();
    let step = BlockPos::new(at.x + 2, at.y + 1, at.z);
    assert!(is_kind(&session, step, BlockKind::Air), "open to walk in");
    session.player.body.pos = Vec3::new(
      f64::from(at.x) + 0.5,
      f64::from(at.y),
      f64::from(at.z) + 0.5,
    );
    run_until(&mut session, "the way out", None, |s| {
      s.dimension() == DimensionId::Overworld
    });
    run_until(&mut session, "the arrival", None, |s| !s.arriving());
    assert_eq!(session.dimension(), DimensionId::Overworld);
    session.close().expect("closes");
  }

  #[test]
  fn r538_a_chunk_saved_without_the_exit_gets_it_when_it_loads() {
    let dir = scratch("end_exit_old");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    go(&mut session, beside());
    // The chunks of an older version: the island, and nothing of the exit.
    let stone = session.world.content().blocks.default_state(
      BlockKind::Rock(haiku_content::RockKind::EndStone),
    );
    let exit = EndExit::bedrock_cells()
      .into_iter()
      .chain(EndExit::portal_cells());
    for p in exit {
      let state = if p.y <= EndExit::centre().y {
        stone
      } else {
        haiku_content::BlockStateId::AIR
      };
      session
        .world
        .set_block(p, state, SetBlockFlags::RAW)
        .expect("loaded");
    }
    assert!(!is_kind(&session, EndExit::centre(), BlockKind::EndPortal));
    run(&mut session, 25);
    for p in EndExit::portal_cells() {
      assert!(is_kind(&session, p, BlockKind::EndPortal), "{p:?}");
    }
    for p in EndExit::bedrock_cells() {
      assert!(is_kind(&session, p, BlockKind::Bedrock), "{p:?}");
    }
    // A second look changes nothing.
    assert_eq!(session.ensure_end_exit(), 0);
    session.close().expect("closes");
  }

  #[test]
  fn r673_the_exit_of_an_older_world_sinks_into_the_floor() {
    let dir = scratch("end_exit_sinks");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    go(&mut session, beside());
    // As it was: bedrock over the whole base, and the portal on it.
    let blocks = &session.world.content().blocks;
    let bedrock = blocks.default_state(BlockKind::Bedrock);
    let portal = blocks.default_state(BlockKind::EndPortal);
    let end_stone = BlockKind::Rock(haiku_content::RockKind::EndStone);
    let stone = blocks.default_state(end_stone);
    for p in EndExit::portal_cells() {
      for (up, state) in [(-1, stone), (0, bedrock), (1, portal)] {
        session
          .world
          .set_block(p.add(0, up, 0), state, SetBlockFlags::RAW)
          .expect("loaded");
      }
    }
    run(&mut session, 25);
    for p in EndExit::portal_cells() {
      assert!(is_kind(&session, p, BlockKind::EndPortal), "{p:?}");
      let (under, over) = (p.add(0, -1, 0), p.add(0, 1, 0));
      assert!(is_kind(&session, under, BlockKind::Bedrock), "{under:?}");
      assert!(is_kind(&session, over, BlockKind::Air), "{over:?}");
    }
    assert_eq!(session.ensure_end_exit(), 0, "a second look");
    session.close().expect("closes");
  }

  /// Lands the player on the arrival platform of the End, where the
  /// session already is, as the end of an End Portal trip does: the trip
  /// waits for its chunks, builds the platform and sets him on it
  /// (`finish_arrival`).
  fn arrive(session: &mut Session) {
    // No creature may stand in the way of a walk.
    session.world.rules.spawn_mobs = false;
    session.arrival = Some(Arrival {
      target: BlockPos::new(100, 50, 0),
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::EndPlatform,
    });
    session.wait_at_focus();
    run_until(session, "the arrival", None, |s| !s.arriving());
  }

  /// Walks the player west with the forward key alone, with no jump,
  /// until he has left the End, and returns the ticks it took. Fails
  /// when he drops under the platform, leaves the middle lane, leaves
  /// the ground, or takes too long.
  fn walk_out_of_the_end(session: &mut Session) -> u32 {
    let west = PlayerInput {
      forward: 1.0,
      yaw: 90.0,
      ..PlayerInput::default()
    };
    let mut ticks = 0;
    let mut in_air = 0;
    loop {
      session.tick(&west).expect("ticks");
      ticks += 1;
      if session.dimension() != DimensionId::End {
        return ticks;
      }
      let at = session.player.body.pos;
      if !session.player.body.on_ground {
        in_air += 1;
      }
      assert!(at.y > 49.5, "he fell at {at:?} after {ticks} ticks");
      assert!((at.z - 0.5).abs() < 0.2, "he left the lane at {at:?}");
      assert!(in_air < 10, "he left the ground at {at:?}");
      assert!(ticks < WALK_TICKS, "the walk stalled at {at:?}");
      thread::sleep(Duration::from_millis(1));
    }
  }

  #[test]
  fn r549_a_walker_reaches_the_exit_from_the_arrival_platform() {
    let dir = scratch("end_causeway_walk");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    arrive(&mut session);
    let start = session.player.body.pos;
    let point = Vec3::new(100.5, 50.0, 0.5);
    assert!((start - point).length() < 0.01, "he starts at {start:?}");
    let ticks = walk_out_of_the_end(&mut session);
    assert!(ticks > 300, "100 cells are not walked in {ticks} ticks");
    run_until(&mut session, "the landing", None, |s| !s.arriving());
    assert_eq!(session.dimension(), DimensionId::Overworld);
    session.close().expect("closes");
  }

  #[test]
  fn r549_a_saved_end_without_the_causeway_gets_it_and_is_walked() {
    let dir = scratch("end_causeway_old");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    // No creature is made here that the saved chunks would bring back
    // into the way of the walk.
    session.world.rules.spawn_mobs = false;
    // Every chunk of the causeway is made: chunks 3 to 7 are `Full`
    // round a point over its middle.
    wait_ring(&mut session, Vec3::new(80.5, 80.0, 0.5));
    // The chunks of an older version hold nothing of the causeway. No
    // tick follows, or the session would write it back.
    for (p, _) in EndCauseway::cells() {
      session
        .world
        .set_block(p, haiku_content::BlockStateId::AIR, SetBlockFlags::RAW)
        .expect("loaded");
    }
    session.close().expect("closes");
    let mut session = reopen(&dir);
    assert_eq!(session.dimension(), DimensionId::End, "saved in the End");
    arrive(&mut session);
    let head = EndCauseway::head();
    assert!(is_kind(&session, head, EndCauseway::KEYSTONE), "the head");
    for (p, kind) in EndCauseway::cells() {
      if session.world.block(p).is_some() {
        assert!(is_kind(&session, p, kind), "{p:?}");
      }
    }
    let ticks = walk_out_of_the_end(&mut session);
    assert!(ticks > 300, "100 cells are not walked in {ticks} ticks");
    run_until(&mut session, "the landing", None, |s| !s.arriving());
    assert_eq!(session.dimension(), DimensionId::Overworld);
    session.close().expect("closes");
  }

  #[test]
  fn r549_only_the_loaded_chunks_are_written_and_the_rest_wait() {
    let dir = scratch("end_causeway_parts");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    // Four chunks east of the platform's chunk, only the east end of the
    // causeway is loaded: chunks 6 to 14 with a load radius of 4.
    let feet = Vec3::new(168.5, 80.0, 0.5);
    wait_ring(&mut session, feet);
    // A ring of 2 is `Full` only when every chunk within 4 is loaded, so
    // these two are there already; the wait states what the test needs.
    // With no chunk 5 beside them they stay `Terrain`.
    let rim = [ChunkPos::new(6, 0), ChunkPos::new(6, -1)];
    run_until(&mut session, "the east end", Some(feet), |s| {
      rim.iter().all(|c| s.world.chunk(*c).is_some())
    });
    let cells = EndCauseway::cells();
    let loaded: Vec<(BlockPos, BlockKind)> = cells
      .iter()
      .copied()
      .filter(|(p, _)| session.world.block(*p).is_some())
      .collect();
    assert!(
      !loaded.is_empty() && loaded.len() < cells.len(),
      "{} of {} cells are loaded",
      loaded.len(),
      cells.len()
    );
    for &(p, kind) in &loaded {
      assert!(is_kind(&session, p, kind), "{p:?} from the generator");
    }
    // Chunks of an older version, then one look of the service.
    for &(p, _) in &loaded {
      session
        .world
        .set_block(p, haiku_content::BlockStateId::AIR, SetBlockFlags::RAW)
        .expect("loaded");
    }
    let written = session.ensure_end_causeway();
    assert_eq!(written as usize, loaded.len());
    for &(p, kind) in &loaded {
      assert!(is_kind(&session, p, kind), "{p:?} is written again");
    }
    assert_eq!(session.ensure_end_causeway(), 0, "a second look");
    session.close().expect("closes");
  }

  #[test]
  fn r549_a_cell_the_player_changed_is_left_as_he_left_it() {
    let dir = scratch("end_causeway_edits");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    arrive(&mut session);
    // He mines one block of the floor and builds in the place of another.
    let mined = BlockPos::new(96, 49, 1);
    let built = BlockPos::new(96, 49, -1);
    let cobble = BlockKind::Rock(haiku_content::RockKind::Cobblestone);
    let stone = session.world.content().blocks.default_state(cobble);
    let air = haiku_content::BlockStateId::AIR;
    for (p, state) in [(mined, air), (built, stone)] {
      session
        .world
        .set_block(p, state, SetBlockFlags::DEFAULT)
        .expect("loaded");
    }
    run(&mut session, 45);
    assert!(is_kind(&session, mined, BlockKind::Air), "not put back");
    assert!(is_kind(&session, built, cobble), "not replaced");
    assert_eq!(session.ensure_end_causeway(), 0);
    // A second arrival builds the platform again and nothing else.
    arrive(&mut session);
    assert!(is_kind(&session, mined, BlockKind::Air), "after an arrival");
    assert!(is_kind(&session, built, cobble), "after an arrival");
    // A chunk without its keystone is a chunk of the old kind: it is
    // written once more, and no other chunk is.
    let key = EndCauseway::keystones()
      .into_iter()
      .find(|k| k.chunk() == mined.chunk())
      .expect("the chunk of the mined cell has a keystone");
    session
      .world
      .set_block(key, air, SetBlockFlags::RAW)
      .expect("loaded");
    assert_eq!(session.ensure_end_causeway(), 2, "keystone and cell");
    assert!(is_kind(&session, key, EndCauseway::KEYSTONE));
    assert!(is_kind(&session, mined, BlockKind::Obsidian));
    assert!(is_kind(&session, built, cobble), "another chunk");
    session.close().expect("closes");
  }
}
