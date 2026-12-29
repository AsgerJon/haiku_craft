//! End Portal frames: placing Eyes of Ender, lighting the ring of twelve
//! frames, and the arrival platform of the End (Spec 1.3.6, R392).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, PropertyKey};
use haiku_core::BlockPos;

use crate::world::World;
use crate::world_event::WorldEvent;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The twelve frames of a ring as offsets from its centre, on the floor
/// plane: the cells of a 5 by 5 square without its four corners (Spec
/// 1.3.6 (L163), 12 frames (L1346); the square's shape is APPROX, R392).
const RING: [(i32, i32); 12] = [
  (-2, -1),
  (-2, 0),
  (-2, 1),
  (2, -1),
  (2, 0),
  (2, 1),
  (-1, -2),
  (0, -2),
  (1, -2),
  (-1, 2),
  (0, 2),
  (1, 2),
];

/// Half the width of the arrival platform beyond its centre column, so
/// the platform is 5 by 5 (Spec 1.3.6 (L164)).
const PLATFORM_REACH: i32 = 2;

/// The blocks of clear air above the arrival platform's floor, 3 (Spec
/// 1.3.6 (L164); the height is inferred, APPROX R392).
const CLEARANCE: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Puts an Eye of Ender into the End Portal Frame at `pos` when the frame
/// is empty. Then every ring through the frame that is now full lights
/// its opening. Returns true when the eye went in (Spec 1.3.6, R392), and
/// tells of it for the sounds (R692).
pub(crate) fn place_eye(w: &mut World, pos: BlockPos) -> bool {
  if w.kind_at(pos) != Some(BlockKind::EndPortalFrame) {
    return false;
  }
  let s = w.block(pos).expect("the frame's kind was read");
  if w.value(s, PropertyKey::Eye) == 1 {
    return false;
  }
  let eyes = eyes_around(w, pos);
  let eyed = w.with(s, PropertyKey::Eye, 1);
  w.put(pos, eyed);
  let opened = light_ring(w, pos);
  w.emit(WorldEvent::EyeFramed { pos, eyes, opened });
  true
}

/// The eyes in the ring that the frame at `pos` belongs to, or 0 when it is
/// in no whole ring. Of more than one the fullest counts (R692).
fn eyes_around(w: &World, pos: BlockPos) -> usize {
  RING
    .iter()
    .filter_map(|&(dx, dz)| {
      eyes_of_ring(w, BlockPos::new(pos.x - dx, pos.y, pos.z - dz))
    })
    .max()
    .unwrap_or(0)
}

/// The eyes in the ring around `centre`, or None when one of its twelve
/// cells holds no frame.
fn eyes_of_ring(w: &World, centre: BlockPos) -> Option<usize> {
  let mut eyes = 0;
  for (dx, dz) in RING {
    let p = BlockPos::new(centre.x + dx, centre.y, centre.z + dz);
    if w.kind_at(p) != Some(BlockKind::EndPortalFrame) {
      return None;
    }
    let s = w.block(p).expect("the frame's kind was read");
    eyes += usize::from(w.value(s, PropertyKey::Eye) == 1);
  }
  Some(eyes)
}

/// Lights the opening of the ring that holds the frame at `pos`, when
/// all twelve of its frames hold an eye and its interior is empty. The
/// frame may stand at any ring cell, so each ring through `pos` is tried.
/// Returns the middle of the opening that is lit now.
fn light_ring(w: &mut World, pos: BlockPos) -> Option<BlockPos> {
  for (dx, dz) in RING {
    let centre = BlockPos::new(pos.x - dx, pos.y, pos.z - dz);
    if ring_full(w, centre) && interior_empty(w, centre) {
      fill_interior(w, centre);
      return Some(centre);
    }
  }
  None
}

/// Whether the twelve frames of the ring around `centre` all hold an eye.
fn ring_full(w: &World, centre: BlockPos) -> bool {
  eyes_of_ring(w, centre) == Some(RING.len())
}

/// Whether the nine cells inside the ring around `centre` are all air.
/// An unloaded cell is not air, so the ring stays dark there.
fn interior_empty(w: &World, centre: BlockPos) -> bool {
  interior(centre)
    .into_iter()
    .all(|p| w.kind_at(p) == Some(BlockKind::Air))
}

/// The nine cells of the opening inside the ring around `centre`, on its
/// floor plane (Spec 1.3.6 (L163), 3 by 3 (inferred, APPROX R392)).
fn interior(centre: BlockPos) -> Vec<BlockPos> {
  let mut out = Vec::with_capacity(9);
  for dz in -1..=1 {
    for dx in -1..=1 {
      out.push(BlockPos::new(centre.x + dx, centre.y, centre.z + dz));
    }
  }
  out
}

/// Writes End Portal blocks into the nine cells inside the ring around
/// `centre`, then runs the neighbour updates once all of them stand.
fn fill_interior(w: &mut World, centre: BlockPos) {
  let portal = w.state_of(BlockKind::EndPortal);
  let cells = interior(centre);
  for &p in &cells {
    w.put_quiet(p, portal);
  }
  w.notify(&cells);
}

/// Builds the End's arrival platform around `at`: a 5 by 5 floor of
/// Obsidian one block below `at`, with three blocks of clear air above
/// it. The platform is written again on every arrival (Spec 1.3.6
/// (L164); the air's height is inferred, APPROX R392).
///
/// # Panics
///
/// When a cell of the platform is not loaded: callers wait for the chunks
/// around `at` first.
pub(crate) fn build_arrival(w: &mut World, at: BlockPos) {
  let obsidian = w.state_of(BlockKind::Obsidian);
  let air = w.state_of(BlockKind::Air);
  let mut cells = Vec::new();
  for dz in -PLATFORM_REACH..=PLATFORM_REACH {
    for dx in -PLATFORM_REACH..=PLATFORM_REACH {
      let floor = BlockPos::new(at.x + dx, at.y - 1, at.z + dz);
      assert!(w.is_loaded(floor), "the arrival floor {floor:?} is loaded");
      w.put_quiet(floor, obsidian);
      cells.push(floor);
      for up in 0..CLEARANCE {
        let p = BlockPos::new(at.x + dx, at.y + up, at.z + dz);
        assert!(w.is_loaded(p), "the arrival air {p:?} is loaded");
        w.put_quiet(p, air);
        cells.push(p);
      }
    }
  }
  w.notify(&cells);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};

  /// The centre of the test ring, one block above the surface.
  fn centre() -> BlockPos {
    BlockPos::new(2, SURFACE + 1, 3)
  }

  /// The twelve frame cells of the ring around `c`.
  fn frames(c: BlockPos) -> Vec<BlockPos> {
    RING
      .iter()
      .map(|&(dx, dz)| BlockPos::new(c.x + dx, c.y, c.z + dz))
      .collect()
  }

  /// Writes the twelve empty frames of the ring around `c` and clears its
  /// opening.
  fn ring(w: &mut World, c: BlockPos) {
    for p in frames(c) {
      put_kind(w, p, BlockKind::EndPortalFrame);
    }
    for p in interior(c) {
      put_kind(w, p, BlockKind::Air);
    }
  }

  #[test]
  fn r392_a_complete_ring_of_eyes_lights_the_opening() {
    let mut w = flat_world();
    ring(&mut w, centre());
    let all = frames(centre());
    let (last, rest) = all.split_last().expect("twelve frames");
    for &p in rest {
      assert!(w.place_eye(p), "{p:?} takes an eye");
    }
    for p in interior(centre()) {
      assert_eq!(w.kind_at(p), Some(BlockKind::Air), "{p:?} stays dark");
    }
    assert!(w.place_eye(*last), "the twelfth eye goes in");
    for p in interior(centre()) {
      assert_eq!(w.kind_at(p), Some(BlockKind::EndPortal), "{p:?} lit");
    }
  }

  #[test]
  fn r692_each_eye_tells_how_many_were_there_and_the_last_what_it_opened() {
    let mut w = flat_world();
    ring(&mut w, centre());
    // A frame beside the ring belongs to none.
    let alone = BlockPos::new(9, SURFACE + 1, 9);
    put_kind(&mut w, alone, BlockKind::EndPortalFrame);
    w.drain_events();
    let told = |w: &mut World, pos: BlockPos| {
      assert!(w.place_eye(pos), "{pos:?} takes an eye");
      let events = w.drain_events();
      let found = events.into_iter().find_map(|event| match event {
        WorldEvent::EyeFramed { pos, eyes, opened } => {
          Some((pos, eyes, opened))
        }
        _ => None,
      });
      found.expect("an eye is told of")
    };
    assert_eq!(told(&mut w, alone), (alone, 0, None));
    for (before, &p) in frames(centre()).iter().enumerate() {
      let opened = (before == 11).then(centre);
      assert_eq!(told(&mut w, p), (p, before, opened));
    }
  }

  #[test]
  fn r392_an_eye_in_a_frame_that_holds_one_is_refused() {
    let mut w = flat_world();
    ring(&mut w, centre());
    let p = frames(centre())[0];
    assert!(w.place_eye(p), "the first eye goes in");
    assert!(!w.place_eye(p), "a second eye is refused");
    let s = w.block(p).expect("the frame is loaded");
    assert_eq!(w.value(s, PropertyKey::Eye), 1, "the eye stays in");
  }

  #[test]
  fn r392_an_eye_on_a_block_that_is_not_a_frame_does_nothing() {
    let mut w = flat_world();
    let stone = BlockPos::new(2, SURFACE, 3);
    assert!(!w.place_eye(stone), "the surface is not a frame");
    assert_ne!(w.kind_at(stone), Some(BlockKind::EndPortal));
  }

  #[test]
  fn r392_the_arrival_platform_is_5_by_5_obsidian_with_3_air_above() {
    let mut w = flat_world();
    let at = BlockPos::new(2, SURFACE + 1, 3);
    w.build_end_arrival(at);
    for dz in -2..=2 {
      for dx in -2..=2 {
        let floor = BlockPos::new(at.x + dx, at.y - 1, at.z + dz);
        assert_eq!(w.kind_at(floor), Some(BlockKind::Obsidian), "{floor:?}");
        for up in 0..3 {
          let p = BlockPos::new(at.x + dx, at.y + up, at.z + dz);
          assert_eq!(w.kind_at(p), Some(BlockKind::Air), "{p:?}");
        }
      }
    }
    let beside = BlockPos::new(at.x + 3, at.y - 1, at.z);
    assert_ne!(w.kind_at(beside), Some(BlockKind::Obsidian), "outside");
  }
}
