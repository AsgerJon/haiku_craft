//! LandWork: what the chunk steps of the session have left to do (R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, ChunkPos, ChunkRect, PosSet};
use haiku_world::ChunkStatus;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The land that belongs to the player: the chunk he is seen in, the load
/// radius around it, and the rectangles that are kept besides, for a
/// respawn that waits and for the End ships in range (R605).
pub(crate) type LandView = (ChunkPos, i32, Vec<ChunkRect>);

/// The lists that the chunk steps keep from tick to tick, so that a tick
/// looks at what changed and not at every loaded chunk (R584).
///
/// `raw` and `bare` hold every chunk that may be ready, and may hold some
/// that are not: a step asks before it acts, and strikes off what is not
/// ready. That loses nothing, since a chunk gets ready only when it or one
/// of its eight neighbours comes, comes back or changes its status, and
/// each of these puts it on the list again (`Session::note_moves`).
///
/// `missing` and `far` are worked out for `view`, and anew when the player
/// enters another chunk.
#[derive(Debug, Default)]
pub(crate) struct LandWork {
  /// The `Terrain` chunks that may be ready to decorate.
  pub(crate) raw: PosSet<ChunkPos>,
  /// The `Decorated` chunks that may be ready to finish.
  pub(crate) bare: PosSet<ChunkPos>,
  /// The positions inside the view that nobody has, the next one last.
  pub(crate) missing: Vec<ChunkPos>,
  /// The loaded chunks beyond what stays loaded, in no order.
  pub(crate) far: Vec<ChunkPos>,
  /// The chests that came with saved chunks and whose blocks nobody has
  /// looked at since: one may have been saved open.
  pub(crate) chests: Vec<BlockPos>,
  /// The chunks that came from the save with a part of an old tower that is
  /// to be raised (R627).
  pub(crate) old_towers: Vec<ChunkPos>,
  /// What `missing` and `far` were worked out for, `None` when they are to
  /// be worked out anew.
  pub(crate) view: Option<LandView>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandWork {
  /// Puts the loaded chunk at `pos` on the list of what comes next for a
  /// chunk of `status`. A `Full` chunk is done.
  pub(crate) fn look_at(&mut self, pos: ChunkPos, status: ChunkStatus) {
    match status {
      ChunkStatus::Terrain => {
        self.raw.insert(pos);
      }
      ChunkStatus::Decorated => {
        self.bare.insert(pos);
      }
      ChunkStatus::Full => {}
    }
  }

  /// Whether `pos` lies inside the load radius of the view, if there is
  /// one, or in a rectangle that is kept besides.
  pub(crate) fn in_view(&self, pos: ChunkPos) -> bool {
    self.view.as_ref().is_some_and(|(centre, reach, kept)| {
      pos.chebyshev(*centre) <= *reach
        || kept.iter().any(|rect| rect.contains(pos))
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r584_a_chunk_goes_on_the_list_of_its_status() {
    let mut work = LandWork::default();
    let at = |x: i32| ChunkPos::new(x, 0);
    work.look_at(at(1), ChunkStatus::Terrain);
    work.look_at(at(2), ChunkStatus::Decorated);
    work.look_at(at(3), ChunkStatus::Full);
    work.look_at(at(1), ChunkStatus::Terrain);
    assert_eq!(work.raw, PosSet::from_iter([at(1)]));
    assert_eq!(work.bare, PosSet::from_iter([at(2)]));
  }

  #[test]
  fn r584_nothing_is_in_view_before_the_first_look() {
    let mut work = LandWork::default();
    let centre = ChunkPos::new(4, -4);
    assert!(!work.in_view(centre));
    work.view = Some((centre, 3, Vec::new()));
    assert!(work.in_view(ChunkPos::new(7, -7)));
    assert!(!work.in_view(ChunkPos::new(8, -4)));
  }

  #[test]
  fn r605_a_rectangle_that_is_kept_belongs_to_the_view() {
    let docks = ChunkRect::around(ChunkPos::new(262_144, 9), 1);
    let work = LandWork {
      view: Some((ChunkPos::new(0, 0), 3, vec![docks])),
      ..LandWork::default()
    };
    assert!(work.in_view(ChunkPos::new(262_145, 8)));
    assert!(!work.in_view(ChunkPos::new(262_146, 8)));
    assert!(work.in_view(ChunkPos::new(-3, 3)));
  }
}
