//! CloudStore: the map of the clouds of the world that is drawn, made while
//! the world loads (R587, R710; docs/sky_design.md, 6).
//!
//! A map takes a few tenths of a second. The first frame of a world used to
//! make it, which was a hitch. Now `begin` has a thread of its own make it
//! as soon as the world is known, and the loading screen waits for it as it
//! waits for the land (`Renderer::terrain_built`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;
use std::thread::{self, JoinHandle};

use crate::cloud_map::CloudMap;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The panic message when no thread can be started for a map (own text,
/// R710).
const NO_THREAD: &str = "a thread for the map of the clouds can be started";

/// The panic message when the thread of a map has stopped before its end,
/// which means that it panicked (own text, R710).
const NO_MAP: &str = "the thread that makes the map of the clouds failed";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The map of the clouds of the drawn world, or the thread that makes it
/// (R710).
#[derive(Debug, Default)]
pub(crate) struct CloudStore {
  /// The map that was made last, or None before the first one.
  held: Option<Arc<CloudMap>>,
  /// The seed of the world whose map is being made, and the thread that
  /// does, or None.
  making: Option<(i64, JoinHandle<CloudMap>)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CloudStore {
  /// A store with no map yet. The one behind the menus is begun here, on a
  /// thread of its own, so that the first picture of the title screen waits
  /// for less of it than if it made it itself.
  ///
  /// # Panics
  ///
  /// When the operating system starts no thread.
  pub(crate) fn new() -> CloudStore {
    thread::Builder::new()
      .name("title-clouds".to_string())
      .spawn(CloudMap::title)
      .expect(NO_THREAD);
    CloudStore::default()
  }

  /// Begins the map of the world with the seed `seed`, unless it is here or
  /// under way. One of another world that is under way is given up.
  ///
  /// # Panics
  ///
  /// When the operating system starts no thread.
  pub(crate) fn begin(&mut self, seed: i64) {
    if self.has(seed) {
      self.making = None;
      return;
    }
    if self.making.as_ref().is_some_and(|(own, _)| *own == seed) {
      return;
    }
    let maker = thread::Builder::new()
      .name("world-clouds".to_string())
      .spawn(move || CloudMap::of(seed))
      .expect(NO_THREAD);
    self.making = Some((seed, maker));
  }

  /// Whether a map is still under way. The loading screen stays until it is
  /// here.
  pub(crate) fn is_making(&self) -> bool {
    self.making.is_some()
  }

  /// Takes the map that is under way once it is finished. Call it in every
  /// frame: it never waits.
  ///
  /// # Panics
  ///
  /// When the thread of the map has panicked.
  pub(crate) fn settle(&mut self) {
    let done = self.making.take_if(|(_, maker)| maker.is_finished());
    if let Some((_, maker)) = done {
      self.held = Some(Arc::new(maker.join().expect(NO_MAP)));
    }
  }

  /// The map of the world with the seed `seed`, or None while it is under
  /// way.
  ///
  /// A world that `begin` was not told of gets its map here and now, so that
  /// a picture with no loading screen before it, as in a test, is whole.
  pub(crate) fn of(&mut self, seed: i64) -> Option<Arc<CloudMap>> {
    self.settle();
    if !self.has(seed) {
      if self.making.as_ref().is_some_and(|(own, _)| *own == seed) {
        return None;
      }
      self.held = Some(Arc::new(CloudMap::of(seed)));
    }
    self.held.clone()
  }

  /// Whether the map of the world with the seed `seed` is here.
  fn has(&self, seed: i64) -> bool {
    self.held.as_ref().is_some_and(|map| map.seed() == seed)
  }

  /// Whether any map is here.
  #[cfg(test)]
  pub(crate) fn holds_one(&self) -> bool {
    self.held.is_some()
  }

  /// As `begin`, with a thread that waits for a word on `go` before it makes
  /// the map, so that a test knows when it is under way.
  #[cfg(test)]
  pub(crate) fn begin_after(
    &mut self,
    seed: i64,
    go: std::sync::mpsc::Receiver<()>,
  ) {
    let maker = thread::spawn(move || {
      go.recv().expect("the test gives the word");
      CloudMap::of(seed)
    });
    self.making = Some((seed, maker));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::mpsc;
  use std::time::Duration;

  /// Waits until the map that is under way is here.
  fn wait(store: &mut CloudStore) {
    for _ in 0..3_000 {
      store.settle();
      if !store.is_making() {
        return;
      }
      thread::sleep(Duration::from_millis(10));
    }
    panic!("the map was never made");
  }

  #[test]
  fn r710_a_map_is_made_beside_the_frames_and_not_in_one() {
    let mut store = CloudStore::default();
    let (word, go) = mpsc::channel();
    store.begin_after(5, go);
    // While it is under way a frame gets none, makes none, and does not
    // wait. Beginning it once more changes nothing.
    store.begin(5);
    store.settle();
    assert!(store.is_making());
    assert!(store.of(5).is_none());
    assert!(!store.holds_one());
    word.send(()).expect("the thread waits for it");
    wait(&mut store);
    let map = store.of(5).expect("it is here");
    assert_eq!(map.seed(), 5);
    let again = store.of(5).expect("it stays");
    assert!(Arc::ptr_eq(&map, &again), "no frame makes another one");
    // The same world again, as after a trip to another dimension.
    store.begin(5);
    assert!(!store.is_making());
  }

  #[test]
  fn r710_another_world_takes_the_place_of_the_one_under_way() {
    let mut store = CloudStore::default();
    let (word, go) = mpsc::channel();
    store.begin_after(5, go);
    store.begin(6);
    word.send(()).expect("nobody waits for that map, but it is made");
    wait(&mut store);
    assert_eq!(store.of(6).map(|map| map.seed()), Some(6));
  }

  #[test]
  fn r710_a_world_nobody_told_of_gets_its_map_at_once() {
    let mut store = CloudStore::default();
    assert_eq!(store.of(7).map(|map| map.seed()), Some(7));
    assert_eq!(store.of(8).map(|map| map.seed()), Some(8));
  }
}
