//! MeshNeed: what the renderer does with a section whose mesh is stale.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many chunks from the eye's chunk a stale section may have a second
/// mesh job started while one is still in flight (own tunable, lag stage
/// 25). Within this reach a block the player breaks or places shows as
/// soon as its own job is done. Farther away, one job per section and
/// level is in flight at a time.
pub(crate) const PROMPT_REACH: u32 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the renderer does with a section whose cached mesh is not built
/// from the section's current revision (lag stage 25).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MeshNeed {
  /// The section holds only air, so it has nothing to draw: that is noted
  /// at once, with no snapshot and no worker job, and what was held of the
  /// section is dropped (R583).
  StoreEmpty,
  /// A job for the section is in flight and nothing new is started: its
  /// result is the current one, or it is stored when it arrives and the
  /// section is asked for again on a later frame.
  Wait,
  /// A snapshot is taken and a worker job is started.
  Submit,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshNeed {
  /// The need of a stale section.
  ///
  /// `empty` says whether the section holds only air. `in_flight` is the
  /// revision of the job in flight for the section and its level, if
  /// any. `revision` is the section's revision now. `reach` is the
  /// distance of its chunk from the eye's chunk, in chunks.
  ///
  /// Before stage 25 every revision change started a new job, and the
  /// result of the older job was thrown away when it arrived. While the
  /// light of a new chunk settled, a section far from the eye was built
  /// many times for nothing. Now such a section waits for its job, shows
  /// the result, and is asked for again only after that.
  pub(crate) fn of(
    empty: bool,
    in_flight: Option<u32>,
    revision: u32,
    reach: u32,
  ) -> MeshNeed {
    if empty {
      return MeshNeed::StoreEmpty;
    }
    match in_flight {
      Some(flying) if flying == revision => MeshNeed::Wait,
      Some(_) if reach > PROMPT_REACH => MeshNeed::Wait,
      _ => MeshNeed::Submit,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn an_air_section_is_stored_empty_whatever_is_in_flight() {
    for in_flight in [None, Some(3), Some(4)] {
      for reach in [0, 5] {
        assert_eq!(
          MeshNeed::of(true, in_flight, 4, reach),
          MeshNeed::StoreEmpty
        );
      }
    }
  }

  #[test]
  fn a_section_with_no_job_is_submitted() {
    assert_eq!(MeshNeed::of(false, None, 4, 0), MeshNeed::Submit);
    assert_eq!(MeshNeed::of(false, None, 4, 6), MeshNeed::Submit);
  }

  #[test]
  fn a_job_of_the_current_revision_is_waited_for() {
    assert_eq!(MeshNeed::of(false, Some(4), 4, 0), MeshNeed::Wait);
    assert_eq!(MeshNeed::of(false, Some(4), 4, 6), MeshNeed::Wait);
  }

  #[test]
  fn a_far_section_waits_for_its_older_job() {
    let far = PROMPT_REACH + 1;
    assert_eq!(MeshNeed::of(false, Some(3), 4, far), MeshNeed::Wait);
  }

  #[test]
  fn a_section_at_the_eye_starts_a_newer_job_at_once() {
    for reach in 0..=PROMPT_REACH {
      assert_eq!(MeshNeed::of(false, Some(3), 4, reach), MeshNeed::Submit);
    }
  }
}
