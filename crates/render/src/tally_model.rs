//! TallyModel: a part of a gate before the challenge rooms as a solid thing,
//! made once from its picture (docs/challenge_gates_design.md, 4; R696).
//!
//! `tally_solid.rs` makes the faces.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::LazyLock;

use haiku_core::{tally_of, TALLY_LEVELS};

use crate::tally_art::{tally_art, TallyArt};
use crate::tally_face::TallyFace;
use crate::tally_marks::TallyMarks;
use crate::tally_part::TallyPart;
use crate::tally_solid::TallySolid;
use crate::tally_tiles::{Layers, TallyTiles};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The parts that are in the art once and on the gate twice, the second time
/// on the side of the arena with front and back turned round.
const ON_BOTH_SIDES: [&str; 3] = ["frame", "lids", "pupil"];

/// The models of the parts of each gate.
static MODELS: LazyLock<[Vec<TallyModel>; TALLY_LEVELS]> =
  LazyLock::new(|| {
    let tiles = TallyTiles::make();
    std::array::from_fn(|at| {
      let art = tally_art(at as u8 + 1);
      models_of(art, &tiles.numbers[at])
    })
  });

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The faces of one part of a gate, where the art has them.
#[derive(Debug)]
pub(crate) struct TallyModel {
  /// The part.
  pub(crate) part: &'static TallyPart,
  /// How many pictures of the part there are. They follow each other.
  pub(crate) pictures: usize,
  /// Which marks are on it.
  pub(crate) marks: TallyMarks,
  /// How far its front and its back stand before the middle of the wall, in
  /// texels: as in the art, or turned round.
  pub(crate) depth: (f64, f64),
  /// Its fronts and backs, one for each tile.
  pub(crate) faces: Vec<TallyFace>,
  /// The edges on its four sides.
  pub(crate) edges: Vec<TallyFace>,
  /// The places of its marks as rectangles, each left, top, right and bottom
  /// in the opening: these flash after a win.
  pub(crate) flashes: Vec<[f64; 4]>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The models of the parts of gate `level`, from the back to the front as in
/// the art.
///
/// # Panics
///
/// When there is no such gate.
pub(crate) fn tally_models(level: u8) -> &'static [TallyModel] {
  tally_of(MODELS.each_ref(), level).as_slice()
}

/// The models of all parts of `art`, whose tiles are `tiles`.
fn models_of(
  art: &'static TallyArt,
  tiles: &[Vec<Layers>],
) -> Vec<TallyModel> {
  let mut out = Vec::new();
  for (part, tiles) in art.parts.iter().zip(tiles) {
    let kin = art.parts.iter().filter(|other| {
      (other.name, other.group) == (part.name, part.group)
    });
    let last = kin.map(|other| other.picture).max();
    let depth = (f64::from(part.front), f64::from(part.back));
    let turned = (-depth.1, -depth.0);
    let depths = if ON_BOTH_SIDES.contains(&part.name) {
      vec![depth, turned]
    } else {
      vec![depth]
    };
    for depth in depths {
      let solid = TallySolid {
        part,
        inks: &art.inks,
        tiles,
        depth,
      };
      out.push(TallyModel {
        part,
        pictures: last.expect("the part itself is among them") + 1,
        marks: TallyMarks::on(part.name),
        depth,
        faces: solid.faces(),
        edges: solid.edges(),
        flashes: solid.flashes(),
      });
    }
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r696_what_is_on_both_sides_of_the_wall_is_turned_round_on_the_other() {
    for level in 1..=5 {
      let models = tally_models(level);
      let twice = models.iter().filter(|model| model.depth.1 > 0.0);
      for model in twice {
        let (front, back) = model.depth;
        let there = models.iter().filter(|other| {
          std::ptr::eq(other.part, model.part)
            && other.depth == (-back, -front)
        });
        assert_eq!(there.count(), 1, "{level}: {}", model.part.name);
      }
      let frames =
        models.iter().filter(|model| model.part.name == "frame").count();
      assert_eq!(frames, 2, "gate {level}");
    }
    let art: usize =
      (1..=5).map(|level| tally_art(level).parts.len()).sum();
    let all: usize = (1..=5).map(|level| tally_models(level).len()).sum();
    // Five frames, and the four lids and the pupil of gate 5.
    assert_eq!(all, art + 10);
  }

  #[test]
  fn r696_a_part_knows_how_many_pictures_follow_each_other() {
    for level in 1..=5 {
      for model in tally_models(level) {
        let moves = match level {
          4 => model.part.name == "stroke",
          5 => ["fire", "lids"].contains(&model.part.name),
          _ => false,
        };
        let want = if moves { 4 } else { 1 };
        assert_eq!(model.pictures, want, "{level}: {}", model.part.name);
        assert!(model.part.picture < model.pictures);
      }
    }
  }
}
