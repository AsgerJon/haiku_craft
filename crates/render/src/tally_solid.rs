//! TallySolid: makes a part of a gate before the challenge rooms solid
//! (docs/challenge_gates_design.md, 4; R696).
//!
//! It is done as a held item is made from its sprite (`ItemModel`): a front
//! and a back, and an edge wherever the texels end. Here a face shows one
//! tile, and an edge a whole line of texels, as far as its tile goes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::tally_face::TallyFace;
use crate::tally_ink::TallyInk;
use crate::tally_part::TallyPart;
use crate::tally_side::TallySide;
use crate::tally_tiles::Layers;
use crate::texture_atlas::TILE_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of a tile in texels.
const SIDE: i32 = TILE_SIDE as i32;

/// The part whose edges along the cut are left out, and the sum of x and y
/// of the cut. They are never seen: shut the halves touch each other, and
/// open the light lies over them (`tally_cut`).
const CUT_PART: (&str, i32) = ("slab", 112);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A part that is being made solid, with the inks of its gate and the tiles
/// of its pieces.
pub(crate) struct TallySolid<'a> {
  /// The part.
  pub(crate) part: &'a TallyPart,
  /// The inks of its gate.
  pub(crate) inks: &'a [TallyInk],
  /// The tiles of its pieces, row by row.
  pub(crate) tiles: &'a [Layers],
  /// How far its front and its back stand before the middle of the wall, in
  /// texels.
  pub(crate) depth: (f64, f64),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallySolid<'_> {
  /// The ink of the texel in `column` and `row`, or None for a hole.
  fn ink(&self, column: i32, row: i32) -> Option<&TallyInk> {
    self.part.ink(column, row).map(|ink| &self.inks[ink])
  }

  /// The face to `side` from `low` to `high` that shows the texels from
  /// `from` up to but not `to`, all in one tile and given as column and row.
  /// None when all of them are holes.
  fn face(
    &self,
    side: TallySide,
    (low, high): ([f64; 3], [f64; 3]),
    (from, to): ((i32, i32), (i32, i32)),
  ) -> Option<TallyFace> {
    let (across, down) = (from.0 / SIDE, from.1 / SIDE);
    let in_row = self.part.wide.div_ceil(SIDE as usize);
    let layers = self.tiles[down as usize * in_row + across as usize];
    let [dull, lit @ ..] = layers;
    // How many texels there are, and how many shine in each look.
    let mut texels = 0;
    let mut shining = [0; 3];
    for row in from.1..to.1 {
      for ink in (from.0..to.0).filter_map(|column| self.ink(column, row)) {
        texels += 1;
        for (count, shine) in shining.iter_mut().zip(ink.shine) {
          *count += u32::from(shine.is_some());
        }
      }
    }
    let (axis, _) = side.way();
    let start = [from.0, from.1];
    let corner = [self.part.x + across * SIDE, self.part.y + down * SIDE];
    let place = [self.part.x, self.part.y];
    let middle = if axis < 2 {
      f64::from(place[axis] + start[axis]) + 0.5
    } else {
      0.0
    };
    Some(TallyFace {
      side,
      low,
      high,
      corner: corner.map(f64::from),
      middle,
      dull: dull.filter(|_| texels > 0)?,
      shines: [0, 1, 2]
        .map(|look| lit[look].filter(|_| shining[look] > 0)),
      whole: shining.map(|count| count == texels),
    })
  }

  /// The fronts and backs, one for each tile in which something is.
  pub(crate) fn faces(&self) -> Vec<TallyFace> {
    let (wide, high) = self.size();
    let mut out = Vec::new();
    for top in (0..high).step_by(SIDE as usize) {
      for left in (0..wide).step_by(SIDE as usize) {
        let end = ((left + SIDE).min(wide), (top + SIDE).min(high));
        for (side, z) in
          [(TallySide::Front, self.depth.0), (TallySide::Back, self.depth.1)]
        {
          let low = self.place(left, top, z);
          let high = self.place(end.0, end.1, z);
          out.extend(self.face(side, (low, high), ((left, top), end)));
        }
      }
    }
    out
  }

  /// The edges on the four sides, wherever a texel has a hole or nothing
  /// beside it. Texels in one line make one edge as far as their tile goes.
  /// A part that is flat has none.
  pub(crate) fn edges(&self) -> Vec<TallyFace> {
    let mut out = Vec::new();
    if self.part.flat {
      return out;
    }
    let (front, back) = self.depth;
    for side in TallySide::EDGES {
      let (axis, sign) = side.way();
      let step = sign as i32;
      let (wide, high) = self.size();
      // The edges to the left and to the right run down a column.
      let (lines, long) =
        if axis == 0 { (wide, high) } else { (high, wide) };
      let texel = |line: i32, at: i32| {
        if axis == 0 { (line, at) } else { (at, line) }
      };
      let ends = |line: i32, at: i32| {
        let (column, row) = texel(line, at);
        let (beyond, below) = texel(line + step, at);
        self.ink(column, row).is_some()
          && self.ink(beyond, below).is_none()
          && !self.is_on_cut(column, row)
      };
      for line in 0..lines {
        let mut at = 0;
        while at < long {
          let first = at;
          at += 1;
          if !ends(line, first) {
            continue;
          }
          while at < long && at % SIDE != 0 && ends(line, at) {
            at += 1;
          }
          // The line on which the texels end.
          let edge = line + i32::from(step > 0);
          let (left, top) = texel(edge, first);
          let (right, bottom) = texel(edge, at);
          let low = self.place(left, top, back);
          let high = self.place(right, bottom, front);
          let shown = (texel(line, first), texel(line + 1, at));
          out.extend(self.face(side, (low, high), shown));
        }
      }
    }
    out
  }

  /// The places of its marks: for each row the texels side by side, and one
  /// rectangle for rows that are alike.
  pub(crate) fn flashes(&self) -> Vec<[f64; 4]> {
    let (wide, high) = self.size();
    let is_mark = |column: i32, row: i32| {
      self.ink(column, row).is_some_and(TallyInk::is_mark)
    };
    let mut out: Vec<[i32; 4]> = Vec::new();
    for row in 0..high {
      let mut column = 0;
      while column < wide {
        let first = column;
        column += 1;
        if !is_mark(first, row) {
          continue;
        }
        while column < wide && is_mark(column, row) {
          column += 1;
        }
        let above = out.iter_mut().find(|area| {
          (area[0], area[2], area[3]) == (first, column, row)
        });
        match above {
          Some(area) => area[3] = row + 1,
          None => out.push([first, row, column, row + 1]),
        }
      }
    }
    let (x, y) = (self.part.x, self.part.y);
    out
      .into_iter()
      .map(|[left, top, right, bottom]| {
        [left + x, top + y, right + x, bottom + y].map(f64::from)
      })
      .collect()
  }

  /// The columns and the rows of the part.
  fn size(&self) -> (i32, i32) {
    (self.part.wide as i32, self.part.high as i32)
  }

  /// The place in the art of the left top corner of the texel in `column`
  /// and `row`, `z` texels before the middle of the wall.
  fn place(&self, column: i32, row: i32, z: f64) -> [f64; 3] {
    let (x, y) = (self.part.x + column, self.part.y + row);
    [f64::from(x), f64::from(y), z]
  }

  /// Whether the texel in `column` and `row` ends at the cut of gate 5.
  fn is_on_cut(&self, column: i32, row: i32) -> bool {
    let (name, sum) = CUT_PART;
    let at = self.part.x + column + self.part.y + row + 1;
    self.part.name == name && (at - sum).abs() <= 1
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use crate::tally_group::TallyGroup;
  use crate::tally_model::{tally_models, TallyModel};

  /// The models of all five gates.
  fn models() -> impl Iterator<Item = &'static TallyModel> {
    (1..=5).flat_map(tally_models)
  }

  /// A part of 3 by 3 texels with a hole in its middle and one at its right
  /// upper corner. Its texels shine in every look, but for the lowest row.
  fn ring() -> (TallyPart, [TallyInk; 2]) {
    let part = TallyPart {
      name: "ring",
      picture: 0,
      x: 10,
      y: 20,
      wide: 3,
      high: 3,
      front: 2.0,
      back: -2.0,
      group: TallyGroup::Still,
      flat: false,
      texels: vec![1, 1, 0, 1, 0, 1, 2, 2, 2],
    };
    let shines = TallyInk {
      letter: b'a',
      dull: 0x10_20_30,
      shine: [None, Some(0xFF_00_00), Some(0x00_FF_00)],
      stuff: "lamp",
    };
    let dull = TallyInk {
      letter: b'b',
      shine: [None; 3],
      stuff: "wood",
      ..shines
    };
    (part, [shines, dull])
  }

  #[test]
  fn r696_a_part_has_an_edge_wherever_its_texels_end() {
    let (part, inks) = ring();
    let solid = TallySolid {
      part: &part,
      inks: &inks,
      tiles: &[[Some(5), None, Some(6), Some(7)]],
      depth: (2.0, -2.0),
    };
    let faces = solid.faces();
    assert_eq!(faces.len(), 2, "a front and a back");
    assert_eq!(faces[0].low, [10.0, 20.0, 2.0]);
    assert_eq!(faces[1].high, [13.0, 23.0, -2.0]);
    let front = &faces[0];
    assert_eq!((front.dull, front.shines), (5, [None, Some(6), Some(7)]));
    assert_eq!(faces[0].whole, [false; 3]);
    let edges = solid.edges();
    let of = |side: TallySide| -> Vec<([f64; 2], [f64; 2], bool)> {
      let mine = edges.iter().filter(|edge| edge.side == side);
      mine
        .map(|edge| {
          let [x, y, z] = edge.low;
          let [to_x, to_y, to_z] = edge.high;
          assert_eq!((z, to_z), (-2.0, 2.0), "as thick as the part");
          ([x, y], [to_x, to_y], edge.whole[1])
        })
        .collect()
    };
    // The whole left side is one edge, half of it dull. The hole in the
    // middle has an edge on each of its sides.
    assert_eq!(of(TallySide::Left), [
      ([10.0, 20.0], [10.0, 23.0], false),
      ([12.0, 21.0], [12.0, 22.0], true),
    ]);
    assert_eq!(of(TallySide::Right), [
      ([11.0, 21.0], [11.0, 22.0], true),
      ([12.0, 20.0], [12.0, 21.0], true),
      ([13.0, 21.0], [13.0, 23.0], false),
    ]);
    assert_eq!(of(TallySide::Up), [
      ([10.0, 20.0], [12.0, 20.0], true),
      ([12.0, 21.0], [13.0, 21.0], true),
      ([11.0, 22.0], [12.0, 22.0], false),
    ]);
    assert_eq!(of(TallySide::Down), [
      ([11.0, 21.0], [12.0, 21.0], true),
      ([10.0, 23.0], [13.0, 23.0], false),
    ]);
    // An edge that does not shine at all has no tile for it.
    let low = edges.iter().find(|edge| {
      edge.side == TallySide::Down && edge.low[1] == 23.0
    });
    assert_eq!(low.expect("the lowest edge").shines, [None; 3]);
  }

  #[test]
  fn r696_every_texel_is_on_one_front_and_on_one_back() {
    for model in models() {
      let part = model.part;
      for side in [TallySide::Front, TallySide::Back] {
        let faces: Vec<&TallyFace> =
          model.faces.iter().filter(|face| face.side == side).collect();
        for at in 0..part.wide * part.high {
          let (column, row) = (at % part.wide, at / part.wide);
          if part.ink(column as i32, row as i32).is_none() {
            continue;
          }
          let x = f64::from(part.x) + column as f64 + 0.5;
          let y = f64::from(part.y) + row as f64 + 0.5;
          let on = faces.iter().filter(|face| {
            (face.low[0]..face.high[0]).contains(&x)
              && (face.low[1]..face.high[1]).contains(&y)
          });
          assert_eq!(on.count(), 1, "{}: {column}, {row}", part.name);
        }
      }
    }
  }

  #[test]
  fn r696_a_part_ends_as_often_on_one_side_as_on_the_other() {
    let long = |model: &TallyModel, side: TallySide| -> f64 {
      let edges = model.edges.iter().filter(|edge| edge.side == side);
      let (axis, _) = side.way();
      edges.map(|edge| edge.high[1 - axis] - edge.low[1 - axis]).sum()
    };
    for model in models() {
      if model.part.flat {
        assert!(model.edges.is_empty(), "{} is paint", model.part.name);
        continue;
      }
      if model.part.name != "slab" {
        let sides = TallySide::EDGES.map(|side| long(model, side));
        assert!(sides[0] > 0.0 && sides[2] > 0.0, "{}", model.part.name);
        assert_eq!(sides[0], sides[1], "{}", model.part.name);
        assert_eq!(sides[2], sides[3], "{}", model.part.name);
        continue;
      }
      // The halves of gate 5 have none along the cut.
      for edge in &model.edges {
        let middle = |k: usize| (edge.low[k] + edge.high[k]) * 0.5;
        let off = middle(0) + middle(1) - 112.0;
        assert!(off.abs() > 1.0, "{off}: an edge in the cut");
      }
    }
  }

  #[test]
  fn r696_no_face_reaches_over_its_tile() {
    for model in models() {
      for face in model.faces.iter().chain(&model.edges) {
        let within = face.uv().iter().flatten().all(|at| {
          (0.0..=1.0).contains(at)
        });
        assert!(within, "{}: {face:?}", model.part.name);
      }
    }
  }

  #[test]
  fn r696_what_flashes_are_the_very_texels_of_the_marks() {
    let (part, inks) = ring();
    let solid = TallySolid {
      part: &part,
      inks: &inks,
      tiles: &[[Some(0); 4]],
      depth: (2.0, -2.0),
    };
    let want = [
      [10.0, 20.0, 12.0, 21.0],
      [10.0, 21.0, 11.0, 22.0],
      [12.0, 21.0, 13.0, 22.0],
    ];
    assert_eq!(solid.flashes(), want);
    let sizes = [1, 2, 3, 4, 5].map(|level| {
      let areas = tally_models(level).iter().flat_map(|model| {
        let shown = model.part.picture == 0;
        model.flashes.iter().filter(move |_| shown)
      });
      areas.map(|[a, b, c, d]| (c - a) * (d - b)).sum::<f64>()
    });
    // The frames of gates 3 and 4 have an eye of the stuff of the marks on
    // both sides of the wall.
    let eyes = [46.0 * 2.0, 56.0 * 2.0];
    let marks = [
      403.0,
      416.0 * 2.0,
      380.0 * 3.0 + eyes[0],
      422.0 * 4.0 + eyes[1],
      630.0 + 619.0 + 408.0 + 492.0 + 192.0 + 288.0,
    ];
    assert_eq!(sizes, marks);
  }
}
