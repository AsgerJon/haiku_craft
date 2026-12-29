//! The pictures of joined glass, made from the one picture that a lone
//! block shows, for a pack that brings none of its own (R615).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::ops::Range;

use haiku_content::{BlockKind, DyeColor};

use crate::glass_picture::{GlassPicture, GLASS_PICTURES};
use crate::texture_atlas::TILE_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The kinds of glass, each with pictures of its own: clear, tinted, and one
/// for each dye.
pub(crate) const GLASS_SETS: usize = 2 + DyeColor::ALL.len();

/// The tiles of one kind of glass in the sheet: its pictures by number, and
/// the edge of its pane.
pub(crate) const GLASS_SET_TILES: usize = GLASS_PICTURES + 1;

/// The place of the edge of a pane among the tiles of its glass.
pub(crate) const GLASS_EDGE: usize = GLASS_PICTURES;

/// The widest frame that is looked for in a picture of glass, in texels: a
/// quarter of the tile (APPROX, ours).
const WIDEST_FRAME: u32 = TILE_SIDE / 4;

/// The width of the frame that is taken for a picture whose inside is too
/// lively to tell the frame from it, in texels: one of the 16 texels of a
/// small picture (APPROX, ours).
const USUAL_FRAME: u32 = TILE_SIDE / 16;

/// The columns of the picture of a pane's edge that are shown, as thick as
/// the pane is drawn (`PLATE_LOW` to `PLATE_HIGH` of mesh_builder/glass.rs).
pub(crate) const EDGE_STRIP: Range<usize> =
  TILE_SIDE as usize * 7 / 16..TILE_SIDE as usize * 9 / 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The block and the pane of kind `set` of glass. Tinted glass has no pane.
///
/// # Panics
///
/// When `set` is `GLASS_SETS` or more.
pub(crate) fn glass_kinds(set: usize) -> (BlockKind, Option<BlockKind>) {
  match set {
    0 => (BlockKind::Glass, Some(BlockKind::GlassPane)),
    1 => (BlockKind::TintedGlass, None),
    _ => {
      let dye = DyeColor::ALL[set - 2];
      let pane = BlockKind::StainedGlassPane(dye);
      (BlockKind::StainedGlass(dye), Some(pane))
    }
  }
}

/// The pictures of joined glass, by the numbers of `GlassPicture`, made from
/// the tile `whole` that a lone block shows: at a side that is open, what is
/// inside is laid over the frame. An inside of one colour is laid there as
/// that colour, and one with a pattern goes on from its own rim.
///
/// Made so from the picture of a lone block in the Faithful pack, they have
/// the outlines of the pictures that the pack brings, texel for texel.
pub(crate) fn joined_pictures(whole: &[u32]) -> Vec<Vec<u32>> {
  let widths = frame_widths(whole);
  let plain = plain_inside(whole);
  (0..GLASS_PICTURES)
    .map(|number| {
      laid_open(whole, widths, plain, GlassPicture::numbered(number))
    })
    .collect()
}

/// The tile of the edges of a pane that shows `side` on its sides and `top`
/// on its edges. Where the two are the same, the pack has no picture of the
/// edge, and where `top` is clear in a part of `EDGE_STRIP`, it is drawn for
/// a pane of another shape and could not be seen on ours. Such an edge has
/// the colour of the frame of the glass `whole` (APPROX, ours).
pub(crate) fn pane_edge(
  whole: &[u32],
  side: &[u32],
  top: &[u32],
) -> Vec<u32> {
  let seen = top
    .chunks(TILE_SIDE as usize)
    .all(|row| row[EDGE_STRIP].iter().all(|&texel| texel >> 24 > 0));
  if top != side && seen {
    return top.to_vec();
  }
  let (frame, _) = most_common(&ring(whole, 0));
  vec![frame; whole.len()]
}

/// The tile `whole` without the parts of its frame that `picture` does not
/// have. `widths` are those of the frame at the top, the bottom, the left
/// and the right, in texels.
///
/// An open part shows the texel `plain`, or, without one, the nearest texel
/// inside. At a corner between a framed side and an open one that is always
/// a texel of the framed side, which so runs on to the edge of the tile.
fn laid_open(
  whole: &[u32],
  widths: [u32; 4],
  plain: Option<u32>,
  picture: GlassPicture,
) -> Vec<u32> {
  let last = TILE_SIDE - 1;
  let framed = picture.framed();
  let dots = picture.dotted();
  // Where the texel at `at` is taken from, on the axis whose low end is the
  // side `low` and whose high end is the side `high`.
  let from = |at: u32, low: usize, high: usize| {
    if at < widths[low] && !framed[low] {
      widths[low]
    } else if at > last - widths[high] && !framed[high] {
      last - widths[high]
    } else {
      at
    }
  };
  let mut out = Vec::with_capacity(whole.len());
  for y in 0..TILE_SIDE {
    for x in 0..TILE_SIDE {
      // The sides in whose frame the texel lies.
      let within = [
        y < widths[0],
        y > last - widths[1],
        x < widths[2],
        x > last - widths[3],
      ];
      let [top, bottom, west, east] = within;
      let corners =
        [top && west, top && east, bottom && west, bottom && east];
      let kept = corners.into_iter().zip(dots).any(|(on, dot)| on && dot);
      let runs_on = within.into_iter().zip(framed).any(|(on, f)| on && f);
      let (from_x, from_y) = if kept {
        (x, y)
      } else {
        (from(x, 2, 3), from(y, 0, 1))
      };
      out.push(match plain {
        Some(plain) if !runs_on && (from_x, from_y) != (x, y) => plain,
        _ => whole[(from_y * TILE_SIDE + from_x) as usize],
      });
    }
  }
  out
}

/// The widths of the frame of the tile `whole` at the top, the bottom, the
/// left and the right, in texels. Each side is as wide as `frame_width`, and
/// wider where the innermost line of the frame goes on inward along the
/// middle half of that side, as at the bottom of some pictures of chill-pack
/// (APPROX, ours).
fn frame_widths(whole: &[u32]) -> [u32; 4] {
  let wide = frame_width(whole);
  if wide == 0 {
    return [0; 4];
  }
  let last = TILE_SIDE - 1;
  let (line, _) = most_common(&ring(whole, wide - 1));
  let goes_on = |side: usize, depth: u32| {
    let (low, high) = (depth, last - depth);
    (WIDEST_FRAME..TILE_SIDE - WIDEST_FRAME).all(|along| {
      let (x, y) =
        [(along, low), (along, high), (low, along), (high, along)][side];
      whole[(y * TILE_SIDE + x) as usize] == line
    })
  };
  [0, 1, 2, 3].map(|side| {
    (wide..WIDEST_FRAME)
      .find(|&depth| !goes_on(side, depth))
      .unwrap_or(WIDEST_FRAME)
  })
}

/// The texel that the inside of the tile `whole` is made of, or None when
/// less than nine in ten of it are that texel (APPROX, ours). The few others
/// are marks that the picture has once, and that would grow into a blot when
/// they were laid over an open side.
fn plain_inside(whole: &[u32]) -> Option<u32> {
  let texels = inside(whole);
  let (plain, count) = most_common(&texels);
  (count * 10 >= texels.len() * 9).then_some(plain)
}

/// The texels of the tile `whole` that no frame reaches.
fn inside(whole: &[u32]) -> Vec<u32> {
  (WIDEST_FRAME..TILE_SIDE / 2)
    .flat_map(|depth| ring(whole, depth))
    .collect()
}

/// The width of the frame of the tile `whole`, in texels: as far in as the
/// last ring of texels that is mostly of another colour than the inside
/// (APPROX, ours). A picture without a frame has a width of 0.
fn frame_width(whole: &[u32]) -> u32 {
  let texels = inside(whole);
  let (plain, count) = most_common(&texels);
  if count * 2 < texels.len() {
    return USUAL_FRAME;
  }
  (0..WIDEST_FRAME)
    .rev()
    .find(|&depth| most_common(&ring(whole, depth)).0 != plain)
    .map_or(0, |depth| depth + 1)
}

/// The texels of the tile `whole` that lie `depth` texels from its edge.
fn ring(whole: &[u32], depth: u32) -> Vec<u32> {
  let last = TILE_SIDE - 1;
  let gap = |at: u32| at.min(last - at);
  (0..TILE_SIDE * TILE_SIDE)
    .filter(|i| gap(i % TILE_SIDE).min(gap(i / TILE_SIDE)) == depth)
    .map(|i| whole[i as usize])
    .collect()
}

/// The texel that is there most often in `texels`, and how often.
///
/// # Panics
///
/// When there are no texels.
fn most_common(texels: &[u32]) -> (u32, usize) {
  let mut counts: BTreeMap<u32, usize> = BTreeMap::new();
  for texel in texels {
    *counts.entry(*texel).or_default() += 1;
  }
  counts
    .into_iter()
    .max_by_key(|&(_, count)| count)
    .expect("a ring of a tile has texels")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  const FRAME: u32 = 0xFF10_2030;
  const LINE: u32 = 0xFFFF_FFFF;
  const CLEAR: u32 = 0;

  /// A tile with a frame `wide` texels wide round a clear inside.
  fn framed_tile(wide: u32) -> Vec<u32> {
    let last = TILE_SIDE - 1;
    let gap = |at: u32| at.min(last - at);
    (0..TILE_SIDE * TILE_SIDE)
      .map(|i| {
        let deep = gap(i % TILE_SIDE).min(gap(i / TILE_SIDE));
        if deep < wide {
          FRAME
        } else {
          CLEAR
        }
      })
      .collect()
  }

  /// The texel of `tile` at (`x`, `y`).
  fn at(tile: &[u32], x: u32, y: u32) -> u32 {
    tile[(y * TILE_SIDE + x) as usize]
  }

  #[test]
  fn r615_the_width_of_a_frame_is_measured() {
    for wide in [0, 1, 2, 4, 8] {
      assert_eq!(frame_width(&framed_tile(wide)), wide, "{wide}");
    }
    // A second line inside the frame belongs to it.
    let mut double = framed_tile(1);
    for i in 0..TILE_SIDE * TILE_SIDE {
      let (x, y) = (i % TILE_SIDE, i / TILE_SIDE);
      let deep = x.min(31 - x).min(y).min(31 - y);
      if deep == 4 {
        double[i as usize] = LINE;
      }
    }
    assert_eq!(frame_width(&double), 5);
    // No two texels alike: the frame cannot be told from the inside.
    let lively: Vec<u32> = (0..TILE_SIDE * TILE_SIDE).collect();
    assert_eq!(frame_width(&lively), USUAL_FRAME);
  }

  #[test]
  fn r615_each_made_picture_has_the_frame_that_its_number_says() {
    for wide in [1, 2, 4] {
      let made = joined_pictures(&framed_tile(wide));
      assert_eq!(made.len(), GLASS_PICTURES);
      for (number, tile) in made.iter().enumerate() {
        let picture = GlassPicture::numbered(number);
        let sides = [(16, 0), (16, 31), (0, 16), (31, 16)];
        let sides = sides.map(|(x, y)| at(tile, x, y) == FRAME);
        assert_eq!(sides, picture.framed(), "sides of {number}");
        let corners = [(0, 0), (31, 0), (0, 31), (31, 31)];
        let [up, down, left, right] = picture.framed();
        let beside =
          [up || left, up || right, down || left, down || right];
        for (place, (x, y)) in corners.into_iter().enumerate() {
          let shown = beside[place] || picture.dotted()[place];
          let texel = at(tile, x, y);
          assert_eq!(texel == FRAME, shown, "corner {place} of {number}");
        }
        assert_eq!(at(tile, 16, 16), CLEAR);
      }
    }
  }

  #[test]
  fn r615_a_frame_may_be_wider_at_one_side() {
    // Two lines of 2 texels round the tile, and at the bottom the inner one
    // is twice as wide, as four colours of chill-pack have it.
    let mut whole = framed_tile(2);
    for i in 0..TILE_SIDE * TILE_SIDE {
      let (x, y) = (i % TILE_SIDE, i / TILE_SIDE);
      let deep = x.min(31 - x).min(y).min(31 - y);
      if deep == 2 || deep == 3 || (deep > 3 && y >= 26) {
        whole[i as usize] = LINE;
      }
    }
    assert_eq!(frame_widths(&whole), [4, 6, 4, 4]);
    let made = joined_pictures(&whole);
    assert_eq!(made[0], whole, "a lone block shows its own picture");
    assert!(made[26].iter().all(|&t| t == CLEAR), "no line inside");
    // Picture 38 has the frame at the bottom alone, from side to side.
    for x in [0, 16, 31] {
      assert_eq!(at(&made[38], x, 25), CLEAR);
      assert_eq!(at(&made[38], x, 26), LINE);
      assert_eq!(at(&made[38], x, 29), LINE);
      assert_eq!(at(&made[38], x, 30), FRAME);
    }
    // Picture 46 has the four corners alone.
    assert_eq!(at(&made[46], 3, 26), LINE);
    assert_eq!(at(&made[46], 4, 26), CLEAR);
  }

  #[test]
  fn r615_a_mark_beside_an_open_side_does_not_grow() {
    let mut whole = framed_tile(2);
    // One mark at the right end of the inside, in row 9.
    whole[(9 * TILE_SIDE + 29) as usize] = LINE;
    let made = joined_pictures(&whole);
    // Picture 1 has the frame but at the right.
    assert_eq!(at(&made[1], 29, 9), LINE, "the mark itself stays");
    assert_eq!(at(&made[1], 30, 9), CLEAR);
    assert_eq!(at(&made[1], 31, 9), CLEAR);
    assert_eq!(at(&made[1], 31, 1), FRAME, "the top runs on");
    assert_eq!(made[0], whole, "a lone block shows its own picture");
  }

  #[test]
  fn r615_a_pattern_inside_runs_on_to_an_open_side() {
    let mut whole = framed_tile(2);
    // A line in every fourth row of the inside: 9, 13, 17 and so on.
    for i in 0..TILE_SIDE * TILE_SIDE {
      let (x, y) = (i % TILE_SIDE, i / TILE_SIDE);
      if y % 4 == 1 && x.min(31 - x).min(y).min(31 - y) >= 2 {
        whole[i as usize] = LINE;
      }
    }
    assert_eq!(plain_inside(&whole), None);
    let made = joined_pictures(&whole);
    assert_eq!(at(&made[1], 31, 9), LINE);
    assert_eq!(at(&made[1], 31, 10), CLEAR);
    assert_eq!(at(&made[1], 31, 1), FRAME, "the top runs on");
  }

  #[test]
  fn r615_the_edge_of_a_pane_is_the_packs_or_of_the_frame() {
    let whole = framed_tile(1);
    let framed = vec![FRAME; whole.len()];
    let own = vec![0xFF00_FF00; whole.len()];
    assert_eq!(pane_edge(&whole, &whole, &own), own);
    assert_eq!(pane_edge(&whole, &whole, &whole), framed);
    // A strip that is only `columns` wide.
    let strip = |columns: Range<u32>| -> Vec<u32> {
      (0..TILE_SIDE * TILE_SIDE)
        .map(|i| {
          if columns.contains(&(i % TILE_SIDE)) {
            LINE
          } else {
            CLEAR
          }
        })
        .collect()
    };
    let shown = strip(14..18);
    assert_eq!(pane_edge(&whole, &whole, &shown), shown, "as Faithful");
    for columns in [20..22, 20..28, 14..16] {
      let top = strip(columns.clone());
      assert_eq!(pane_edge(&whole, &whole, &top), framed, "{columns:?}");
    }
  }

  #[test]
  fn r615_every_kind_of_glass_has_a_set() {
    let mut kinds = Vec::new();
    for set in 0..GLASS_SETS {
      let (block, pane) = glass_kinds(set);
      kinds.push(block);
      kinds.extend(pane);
    }
    assert_eq!(kinds.len(), 35, "18 blocks and 17 panes");
    for dye in DyeColor::ALL {
      assert!(kinds.contains(&BlockKind::StainedGlass(dye)));
      assert!(kinds.contains(&BlockKind::StainedGlassPane(dye)));
    }
  }
}
