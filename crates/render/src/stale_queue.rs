//! StaleQueue: the sections that wait for a new mesh, nearest first.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, SectionPos, Vec3};

use crate::renderer::section_centre;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sections whose mesh is stale and not asked for yet, in the order
/// of their distance from the eye (R583).
///
/// The list lives between frames. It is put in order when a section came
/// in or the eye entered another section, and not in every frame. What
/// waits here may have changed since: whoever takes a section checks
/// that it still needs a mesh.
#[derive(Debug)]
pub(crate) struct StaleQueue {
  /// The waiting sections with the square of the distance of their
  /// centre from `eye`. In order, the nearest one is last.
  waiting: Vec<(f64, SectionPos)>,
  /// The eye the distances were measured from, or None before the first
  /// `order`, when every distance is 0.
  eye: Option<Vec3>,
  /// Whether `waiting` is in order.
  sorted: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StaleQueue {
  /// An empty list.
  pub(crate) fn new() -> StaleQueue {
    StaleQueue {
      waiting: Vec::new(),
      eye: None,
      sorted: true,
    }
  }

  /// Whether no section waits.
  pub(crate) fn is_empty(&self) -> bool {
    self.waiting.is_empty()
  }

  /// Drops every waiting section.
  pub(crate) fn clear(&mut self) {
    self.waiting.clear();
    self.sorted = true;
  }

  /// Adds section `at`. The list is out of order until `order`.
  pub(crate) fn push(&mut self, at: SectionPos) {
    let gap = self.eye.map_or(0.0, |eye| gap_to(at, eye));
    self.waiting.push((gap, at));
    self.sorted = false;
  }

  /// Keeps the sections that `keep` says true for, in the order they are
  /// in.
  pub(crate) fn retain(&mut self, mut keep: impl FnMut(SectionPos) -> bool) {
    self.waiting.retain(|&(_, at)| keep(at));
  }

  /// Puts the list in order for `eye`. It costs nothing when no section
  /// came in and the eye is still in the section it was in.
  ///
  /// APPROX: the distances are those from the point where the eye
  /// entered its section, so two sections that are nearly as far as each
  /// other may change places. Only the order of the mesh jobs hangs on
  /// it.
  pub(crate) fn order(&mut self, eye: Vec3) {
    let section = |eye: Vec3| BlockPos::containing(eye).section();
    if self.eye.map(section) != Some(section(eye)) {
      self.eye = Some(eye);
      for (gap, at) in &mut self.waiting {
        *gap = gap_to(*at, eye);
      }
      self.sorted = false;
    }
    if self.sorted {
      return;
    }
    // Equal distances go by the position, so that the order is the same
    // on every run. The sort is a stable one, which passes over the part
    // that is in order already.
    self.waiting.sort_by(|a, b| {
      let place = |at: SectionPos| (at.x, at.z, at.y);
      b.0
        .total_cmp(&a.0)
        .then_with(|| place(b.1).cmp(&place(a.1)))
    });
    self.sorted = true;
  }

  /// Takes the nearest section out of the list.
  ///
  /// # Panics
  ///
  /// When a section came in since the list was put in order.
  pub(crate) fn pop(&mut self) -> Option<SectionPos> {
    assert!(self.sorted, "the stale sections are put in order first");
    self.waiting.pop().map(|(_, at)| at)
  }
}

/// The square of the distance from `eye` to the centre of section `at`.
fn gap_to(at: SectionPos, eye: Vec3) -> f64 {
  (section_centre(at) - eye).length_sq()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The section at (`x`, `y`, `z`).
  fn at(x: i32, y: i32, z: i32) -> SectionPos {
    SectionPos { x, y, z }
  }

  /// Everything in `queue`, in the order it is taken.
  fn taken(queue: &mut StaleQueue) -> Vec<SectionPos> {
    std::iter::from_fn(|| queue.pop()).collect()
  }

  #[test]
  fn r583_the_nearest_section_is_taken_first() {
    let mut queue = StaleQueue::new();
    let eye = Vec3::new(8.0, 72.0, 8.0);
    for section in [at(9, 4, 0), at(0, 4, 0), at(0, 0, 0), at(-2, 4, 0)] {
      queue.push(section);
    }
    queue.order(eye);
    let want = vec![at(0, 4, 0), at(-2, 4, 0), at(0, 0, 0), at(9, 4, 0)];
    assert_eq!(taken(&mut queue), want);
    assert!(queue.is_empty());
  }

  #[test]
  fn r583_sections_as_far_as_each_other_go_by_their_position() {
    let eye = Vec3::new(8.0, 24.0, 8.0);
    let ring = [at(1, 0, 0), at(-1, 0, 0), at(0, 0, 1), at(0, 0, -1)];
    let want = vec![at(-1, 0, 0), at(0, 0, -1), at(0, 0, 1), at(1, 0, 0)];
    for turn in 0..ring.len() {
      let mut queue = StaleQueue::new();
      for k in 0..ring.len() {
        queue.push(ring[(k + turn) % ring.len()]);
      }
      queue.order(eye);
      assert_eq!(taken(&mut queue), want, "turn {turn}");
    }
  }

  #[test]
  fn r583_an_eye_in_another_section_changes_the_order() {
    let mut queue = StaleQueue::new();
    queue.push(at(0, 0, 0));
    queue.push(at(10, 0, 0));
    queue.order(Vec3::new(8.0, 8.0, 8.0));
    queue.order(Vec3::new(170.0, 8.0, 8.0));
    queue.push(at(9, 0, 0));
    queue.order(Vec3::new(170.0, 8.0, 8.0));
    let want = vec![at(10, 0, 0), at(9, 0, 0), at(0, 0, 0)];
    assert_eq!(taken(&mut queue), want);
  }

  #[test]
  fn r583_a_list_stays_in_order_when_sections_leave_it() {
    let mut queue = StaleQueue::new();
    for x in [3, 1, 0, 2] {
      queue.push(at(x, 0, 0));
    }
    queue.order(Vec3::new(8.0, 8.0, 8.0));
    queue.retain(|section| section.x != 1);
    let want = vec![at(0, 0, 0), at(2, 0, 0), at(3, 0, 0)];
    assert_eq!(taken(&mut queue), want);
  }

  #[test]
  #[should_panic(expected = "put in order first")]
  fn r583_a_list_out_of_order_is_not_read() {
    let mut queue = StaleQueue::new();
    queue.push(at(0, 0, 0));
    queue.pop();
  }
}
