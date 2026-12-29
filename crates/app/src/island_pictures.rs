//! IslandPictures: the pictures of the islands on the screen of the bath,
//! painted one a frame (docs/aether_design.md, 10.3 and 11; R620).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_game::{UiFrame, UiPrim, WakeAt};
use haiku_render::PackImage;
use haiku_world::LandMap;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pictures of the islands that the screen of the bath has shown since
/// it opened.
///
/// A picture costs the renderer up to a millisecond (estimate), so a frame
/// has one painted at the most, and only for an island that is in view. The
/// islands come out of the white one after the other, so each has its
/// picture by then, but for a moment where a whole row comes into view.
#[derive(Debug, Default)]
pub struct IslandPictures {
  /// The picture of each place, and before it what it was painted from:
  /// whether the map of the land was there, and the colour of the light.
  known: HashMap<WakeAt, ((bool, u32), PackImage)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl IslandPictures {
  /// The picture of the land round `at`, or None while it is not painted.
  pub fn of(&self, at: WakeAt) -> Option<&PackImage> {
    self.known.get(&at).map(|(_, picture)| picture)
  }

  /// Follows the islands of `frame`, that of this frame: has `paint` make
  /// the picture of the first of them that has none, or whose map has come
  /// or whose light has changed since. `map_of` gives the map of a place,
  /// once it is there. Returns whether there is a new picture, so that the
  /// frame has to be painted although its primitives are the same (R586).
  pub fn follow<'m>(
    &mut self,
    frame: &UiFrame,
    map_of: impl Fn(WakeAt) -> Option<&'m LandMap>,
    paint: impl FnOnce(Option<&LandMap>, u32) -> PackImage,
  ) -> bool {
    let due = frame.prims.iter().find_map(|prim| {
      let UiPrim::Island { at, light, .. } = prim else {
        return None;
      };
      let map = map_of(*at);
      let from = (map.is_some(), *light);
      let known = self.known.get(at).is_some_and(|known| known.0 == from);
      (!known).then_some((*at, map, from))
    });
    let Some((at, map, from)) = due else {
      return false;
    };
    let picture = paint(map, from.1);
    self.known.insert(at, (from, picture));
    true
  }

  /// Forgets all pictures, once the screen of the bath is closed: the land
  /// may be another one when it opens again.
  pub fn clear(&mut self) {
    self.known.clear();
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::{BlockPos, DimensionId};
  use haiku_game::UiRect;
  use haiku_render::default_world_picture;

  /// The cell of the place `index`.
  fn cell(index: i32) -> BlockPos {
    BlockPos::new(100 * index, 64, 0)
  }

  /// The place `index`.
  fn place(index: i32) -> WakeAt {
    WakeAt::Home(DimensionId::Overworld, cell(index))
  }

  /// A frame with the islands `shown`, each as the index of its place and
  /// the colour of its light, and something else between them.
  fn frame_of(shown: &[(i32, u32)]) -> UiFrame {
    let mut frame = UiFrame::new();
    for &(index, light) in shown {
      frame.push(UiPrim::Island {
        rect: UiRect::new(7, 0, 129, 144),
        card: UiRect::new(0, 0, 144, 168),
        at: place(index),
        light,
        name: "Taiga".to_string(),
        line: "your bed".to_string(),
        words: 1,
        alpha: 1.0,
        picked: false,
        open: true,
        shown: (0, 240),
      });
      frame.push(UiPrim::Dim);
    }
    frame
  }

  /// Follows `frame` once with the maps `maps`. Returns the light of the
  /// island that was painted and whether its map was there, or None.
  fn step(
    pictures: &mut IslandPictures,
    frame: &UiFrame,
    maps: &HashMap<WakeAt, LandMap>,
  ) -> Option<(u32, bool)> {
    let mut painted = None;
    let new = pictures.follow(
      frame,
      |at| maps.get(&at),
      |map, light| {
        painted = Some((light, map.is_some()));
        default_world_picture()
      },
    );
    assert_eq!(new, painted.is_some(), "a new picture has to be shown");
    painted
  }

  #[test]
  fn r620_a_frame_paints_one_picture_and_only_of_what_is_in_view() {
    let maps = HashMap::new();
    let mut pictures = IslandPictures::default();
    let first = frame_of(&[(2, 12), (0, 10), (1, 11)]);
    for (light, there) in [(12, 1), (10, 2), (11, 3)] {
      assert_eq!(pictures.known.len(), there - 1);
      let painted = step(&mut pictures, &first, &maps);
      assert_eq!(painted, Some((light, false)), "in their order");
      assert_eq!(pictures.known.len(), there);
    }
    assert!((0..3).all(|index| pictures.of(place(index)).is_some()));
    assert!(pictures.of(place(3)).is_none(), "it is out of view");
    for _ in 0..3 {
      assert_eq!(step(&mut pictures, &first, &maps), None, "at rest");
    }
    // He scrolls: one of them stays, and another one comes into view. Those
    // that go out of view are kept.
    let next = frame_of(&[(1, 11), (3, 13)]);
    assert_eq!(step(&mut pictures, &next, &maps), Some((13, false)));
    assert_eq!(step(&mut pictures, &next, &maps), None);
    assert_eq!(step(&mut pictures, &first, &maps), None);
    assert_eq!(step(&mut pictures, &UiFrame::new(), &maps), None);
  }

  #[test]
  fn r620_a_picture_is_painted_anew_when_its_map_or_its_light_changes() {
    let mut maps = HashMap::new();
    let mut pictures = IslandPictures::default();
    let frame = frame_of(&[(0, 10), (1, 11)]);
    assert_eq!(step(&mut pictures, &frame, &maps), Some((10, false)));
    assert_eq!(step(&mut pictures, &frame, &maps), Some((11, false)));
    maps.insert(place(1), LandMap::new(cell(1), false));
    assert_eq!(step(&mut pictures, &frame, &maps), Some((11, true)));
    assert_eq!(step(&mut pictures, &frame, &maps), None, "once");
    // The map says that nothing is left there, and the light is another.
    let gone = frame_of(&[(0, 10), (1, 99)]);
    assert_eq!(step(&mut pictures, &gone, &maps), Some((99, true)));
    assert_eq!(step(&mut pictures, &gone, &maps), None);
    // The screen closes and opens again.
    pictures.clear();
    assert!(pictures.of(place(0)).is_none());
    assert_eq!(step(&mut pictures, &gone, &maps), Some((10, false)));
  }
}
