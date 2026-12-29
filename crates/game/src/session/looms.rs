//! The Wing Looms of the End ships in the session: their clock, their
//! light and their sounds (the End ship design, 7.6 and 9; R601).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_content::{BlockKind, PropertyKey};
use haiku_core::{BlockPos, ChunkPos};
use haiku_items::{BlockEntity, LoomStep};
use haiku_world::SetBlockFlags;

use super::{block_centre, Session};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks of work between two sounds of the shuttle (the End ship design,
/// 15; APPROX, R601).
const SHUTTLE_TICKS: u32 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Step 8a, after the brewing stands: ticks the Wing Looms in the ticking
  /// set, and tells of each one that has started, which may wake its ship
  /// (`loom_started`; R601).
  pub(super) fn tick_looms(&mut self, ticking: &[ChunkPos]) {
    for at in self.run_looms(ticking) {
      self.loom_started(at);
    }
  }

  /// Ticks the Wing Looms in the ticking set, and returns those that took
  /// their fruit in this tick.
  ///
  /// The lecterns that hold an entity are looked after in the same walk
  /// over the block entities (`keep_stand`).
  fn run_looms(&mut self, ticking: &[ChunkPos]) -> Vec<BlockPos> {
    let mut positions = self.block_entities.positions_where(|e| {
      matches!(e, BlockEntity::WingLoom(_) | BlockEntity::Lectern(_))
    });
    positions.retain(|p| ticking.contains(&p.chunk()));
    let mut started = Vec::new();
    for pos in positions {
      match self.block_entities.get(pos) {
        Some(BlockEntity::WingLoom(_)) => {
          if self.tick_loom(pos) == LoomStep::Started {
            started.push(pos);
          }
        }
        Some(BlockEntity::Lectern(_)) => self.keep_stand(pos),
        _ => {}
      }
    }
    started
  }

  /// Ticks the Wing Loom at `pos`. Its block is lit while it works, which
  /// is set right whatever it was, and the fruit it takes, its shuttle and
  /// the finished wings are heard.
  ///
  /// A loom whose block is gone does nothing: the event of the lost block,
  /// which comes later in this tick, takes it out of the world.
  fn tick_loom(&mut self, pos: BlockPos) -> LoomStep {
    let content = self.world.content();
    let state = self
      .world
      .block(pos)
      .expect("a block entity sits in a loaded chunk");
    if content.blocks.kind_of(state) != BlockKind::WingLoom {
      return LoomStep::Idle;
    }
    let Some(BlockEntity::WingLoom(loom)) = self.block_entities.get_mut(pos)
    else {
      panic!("no wing loom block entity at {pos:?}");
    };
    let step = loom.tick(content);
    let done = loom.progress_ticks();
    let working = u8::from(loom.work_left > 0);
    let lit = content.blocks.with_value(state, PropertyKey::Lit, working);
    if lit != state {
      self
        .world
        .set_block(pos, lit, SetBlockFlags::DEFAULT)
        .expect("the cell of a loom accepts its lit state");
    }
    let sound = match step {
      LoomStep::Idle => None,
      LoomStep::Started => Some(Sound::LoomTakes),
      LoomStep::Working => {
        done.is_multiple_of(SHUTTLE_TICKS).then_some(Sound::Shuttle)
      }
      LoomStep::Finished => Some(Sound::EquipWings),
    };
    if let Some(sound) = sound {
      self.play_sound(sound, VoicePlace::At(block_centre(pos)));
    }
    step
  }

  /// Takes the entity of the lectern at `pos` out of the world when its
  /// block is gone, and spills the book that could have been taken.
  ///
  /// The world sends no `BlockEntityLost` for a lectern, since most of them
  /// hold none (R246). Without this a chest that a command puts in the
  /// place of the stand would find the entry of the lectern.
  fn keep_stand(&mut self, pos: BlockPos) {
    let state = self
      .world
      .block(pos)
      .expect("a block entity sits in a loaded chunk");
    let kind = self.world.content().blocks.kind_of(state);
    if kind != BlockKind::Lectern {
      self.lose_entry(pos);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::super::menu_tests::{
    dropped, put, route_events, scratch, session_in, stack, AT, CENTRE,
  };
  use super::*;
  use haiku_content::{Content, FoodKind, ItemKind};
  use haiku_items::{BookId, ItemStack, Lectern, Menu, WingLoom, LOOM_TICKS};

  /// `n` Chorus Fruit.
  fn fruit(n: u8) -> ItemStack {
    stack(ItemKind::Food(FoodKind::ChorusFruit), n)
  }

  /// Puts a loom with `n` fruit at `AT`.
  fn put_loom(session: &mut Session, n: u8) {
    put(session, AT, BlockKind::WingLoom);
    let loom = WingLoom {
      fruit: Some(fruit(n)),
      ..WingLoom::new()
    };
    let entity = BlockEntity::WingLoom(Box::new(loom));
    session.block_entities.insert(AT, entity);
  }

  /// The loom at `AT`.
  fn loom(session: &mut Session) -> &mut WingLoom {
    match session.block_entities.get_mut(AT) {
      Some(BlockEntity::WingLoom(loom)) => loom,
      other => panic!("no loom, but {other:?}"),
    }
  }

  /// Whether the block of the loom at `AT` is lit.
  fn is_lit(session: &Session) -> bool {
    let state = session.world.block(AT).expect("a loaded cell");
    let blocks = &Content::get().blocks;
    blocks.value(state, PropertyKey::Lit) == Some(1)
  }

  #[test]
  fn r601_a_loom_is_lit_for_the_400_ticks_of_its_work() {
    let mut session = session_in(&scratch("loom_clock"));
    put_loom(&mut session, 32);
    assert!(!is_lit(&session));
    session.tick_looms(&[CENTRE]);
    for tick in 0..LOOM_TICKS {
      assert!(is_lit(&session), "tick {tick} of the work");
      assert_eq!(loom(&mut session).work_left, LOOM_TICKS - tick);
      assert!(loom(&mut session).wings.is_none(), "tick {tick}");
      session.tick_looms(&[CENTRE]);
    }
    assert!(!is_lit(&session), "it rests");
    let wings = Some(stack(ItemKind::Elytra, 1));
    assert_eq!(loom(&mut session).wings, wings, "one new pair");
    session.tick_looms(&[CENTRE]);
    assert!(!is_lit(&session));
    assert_eq!(loom(&mut session).wings, wings);
    // The change of its light is no lost block.
    route_events(&mut session);
    assert_eq!(loom(&mut session).wings, wings);
  }

  #[test]
  fn r601_each_start_of_a_loom_is_told_once() {
    // 64 fruit are two pairs, and the wings are taken as they are made.
    let mut session = session_in(&scratch("loom_starts"));
    put_loom(&mut session, 64);
    let mut starts: Vec<u32> = Vec::new();
    let mut made = 0;
    for tick in 0..1_000 {
      for at in session.run_looms(&[CENTRE]) {
        assert_eq!(at, AT);
        starts.push(tick);
      }
      made += u32::from(loom(&mut session).wings.take().is_some());
    }
    assert_eq!(starts, [0, LOOM_TICKS + 1], "one tick a start");
    assert_eq!(made, 2);
  }

  #[test]
  fn r601_a_loom_is_heard_at_its_start_every_20_ticks_and_at_its_end() {
    let mut session = session_in(&scratch("loom_sounds"));
    put_loom(&mut session, 32);
    let mut heard = Vec::new();
    for tick in 0..LOOM_TICKS + 50 {
      let before = session.sound_count;
      session.tick_looms(&[CENTRE]);
      if session.sound_count > before {
        heard.push(tick);
      }
    }
    let wanted: Vec<u32> = (0..=20).map(|n| n * SHUTTLE_TICKS).collect();
    assert_eq!(heard, wanted, "0, 20 and so on up to 400");
    assert_eq!(session.sound_count, 21, "one sound at a time");
  }

  #[test]
  fn r601_a_loom_out_of_the_ticking_chunks_stands_still() {
    let mut session = session_in(&scratch("loom_far"));
    put_loom(&mut session, 32);
    let beside = ChunkPos::new(CENTRE.x + 1, CENTRE.z);
    session.tick_looms(&[beside]);
    assert_eq!(loom(&mut session).work_left, 0);
    session.tick_looms(&[beside, CENTRE]);
    session.tick_looms(&[beside]);
    assert_eq!(loom(&mut session).work_left, LOOM_TICKS);
  }

  #[test]
  fn r601_a_loom_whose_block_goes_spills_and_closes_its_screen() {
    let mut session = session_in(&scratch("loom_gone"));
    put_loom(&mut session, 40);
    session.tick_looms(&[CENTRE]);
    session.player.menu = Some(Menu::wing_loom(AT));
    put(&mut session, AT, BlockKind::Air);
    // The event has not come yet, and the loom does not work on.
    session.tick_looms(&[CENTRE]);
    assert_eq!(loom(&mut session).work_left, LOOM_TICKS);
    route_events(&mut session);
    assert!(session.player.menu.is_none(), "the screen closes");
    assert!(session.block_entities.get(AT).is_none());
    let spilled: u32 =
      dropped(&session).iter().map(|s| u32::from(s.count)).sum();
    assert_eq!(spilled, 40, "the fruit of the pair in progress too");
  }

  #[test]
  fn r601_a_stand_that_a_command_replaces_spills_its_book() {
    let mut session = session_in(&scratch("stand_gone"));
    put(&mut session, AT, BlockKind::Lectern);
    let stand = BlockEntity::Lectern(Lectern {
      book: Some(BookId::ToSteerHer),
      fixed: false,
    });
    session.block_entities.insert(AT, stand.clone());
    session.tick_looms(&[CENTRE]);
    assert_eq!(session.block_entities.get(AT), Some(&stand), "it stays");
    put(&mut session, AT, BlockKind::Chest);
    session.tick_looms(&[CENTRE]);
    assert!(session.block_entities.get(AT).is_none(), "the cell is free");
    assert_eq!(dropped(&session), [stack(ItemKind::ShipBook, 1)]);
  }
}
