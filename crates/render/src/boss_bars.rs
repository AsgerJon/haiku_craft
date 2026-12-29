//! The bars at the top of the picture: that of the dragon, and under it that
//! of a crystal (docs/dragon_design.md, 10.1; R646).
//!
//! Hers is of steel as long as the towers feed her: always full, with a stud
//! for each tower and a padlock in the middle. Then it breaks into six
//! pieces, one for each part of her heart. That of a crystal is violet, and
//! red while its time runs down.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_core::Rgb;
use haiku_mobs::{BossBar, BossBarLook};

use crate::gui_painter::{text_span, GuiPainter};
use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of a bar in canvas units (docs/dragon_design.md, 10.1).
const WIDTH: i32 = 182;

/// The height of a bar in canvas units (docs/dragon_design.md, 10.1).
const HEIGHT: i32 = 5;

/// The units from the top of the canvas to the name of the first bar, and
/// from the last bar to what lies under all of them (APPROX, R646).
const NAME_TOP: i32 = 2;

/// The units from the top of the canvas to the first bar (APPROX, R646).
const BAR_TOP: i32 = 12;

/// The units from one bar to the next (APPROX, R646).
const PITCH: i32 = 19;

/// The units from the top of a bar down to where its room ends: there the
/// name of the next bar begins, or the readout of the target. What falls off
/// a bar is cut there.
const ROOM: i32 = PITCH + NAME_TOP - BAR_TOP;

/// The six pieces of her heart, from the left (docs/dragon_design.md, 10.1).
/// Each of them is a unit shorter at both ends.
const EDGES: [i32; 7] = [0, 30, 61, 91, 121, 152, 182];

/// The middles of the four studs (docs/dragon_design.md, 10.1).
const STUDS: [i32; 4] = [23, 68, 114, 159];

/// The units from the middle of a stud to its edge.
const STUD_REACH: i32 = 2;

/// The unit at which the padlock begins, which is in the middle of the bar.
const LOCK_LEFT: i32 = 86;

/// The width of the padlock in units.
const LOCK_WIDTH: i32 = 9;

/// The units that the padlock stands up over the bar.
const LOCK_RISE: i32 = 2;

/// How far something falls before it is gone, in units (APPROX, R646).
const FALL: i32 = 8;

/// A stud whose tower stands (docs/dragon_design.md, 10.1). `inked` says
/// what the signs are.
const STUD_LIT: [&str; 5] = [
  "..#..",
  ".#o#.",
  "#owo#",
  ".#o#.",
  "..#..",
];

/// A stud whose tower is gone.
const STUD_OUT: [&str; 5] = [
  "..#..",
  ".#x#.",
  "#xxx#",
  ".#x#.",
  "..#..",
];

/// The padlock. The top of its bow is of light steel, since it stands before
/// the sky, and the rest of its outline is dark, since it lies on steel.
const PADLOCK: [&str; 9] = [
  "..sssss..",
  ".ss...ss.",
  ".e.....e.",
  ".e.....e.",
  "eeeeeeeee",
  "esss#ssse",
  "esss#ssse",
  "essssssse",
  ".eeeeeee.",
];

/// The alpha of the white over a bar that is lit, by `BossBar::flash`
/// (APPROX, R646).
const SHINE: [u32; 4] = [0, 0x50, 0x90, 0xD0];

/// The flash at which hers jumps up by a unit: that of the tick in which it
/// is struck.
const JUMPS_AT: u8 = 3;

/// White without its alpha.
const WHITE: u32 = 0x00_FF_FF_FF;

/// The alpha of a colour that hides all that is under it.
const OPAQUE: u32 = 0xFF_00_00_00;

/// The colour of the names (APPROX, R646).
const NAME_RGB: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The colour of the gaps and of the edges (docs/dragon_design.md, 10.1).
const GAP: u32 = 0x10_10_14;

/// Steel (docs/dragon_design.md, 10.1).
const STEEL: u32 = 0xC8_CC_D4;

/// The edge of steel (docs/dragon_design.md, 10.1).
const STEEL_EDGE: u32 = 0x50_54_5C;

/// A lit stud (docs/dragon_design.md, 10.1).
const LIT: u32 = 0xE8_3C_C8;

/// A stud that has gone out (docs/dragon_design.md, 10.1).
const OUT: u32 = 0x2A_24_30;

/// The bar of steel (APPROX, R646, as all colours of the four bars that the
/// design does not name).
const STEEL_BAR: BarArt = BarArt {
  back: UiSprite::BossWhiteBack,
  front: UiSprite::BossWhiteFront,
  empty: 0x26_28_2E,
  fill: STEEL,
  edge: STEEL_EDGE,
};

/// The bar of her heart (APPROX, R646).
const HEART_BAR: BarArt = BarArt {
  back: UiSprite::BossPinkBack,
  front: UiSprite::BossPinkFront,
  empty: 0x2E_10_28,
  fill: LIT,
  edge: 0x7A_1C_6A,
};

/// The bar of a crystal (APPROX, R646).
const CRYSTAL_BAR: BarArt = BarArt {
  back: UiSprite::BossPurpleBack,
  front: UiSprite::BossPurpleFront,
  empty: 0x1E_10_30,
  fill: 0xA0_58_F0,
  edge: 0x4A_1C_7A,
};

/// The bar of a crystal whose time runs down (APPROX, R646).
const CLOCK_BAR: BarArt = BarArt {
  back: UiSprite::BossRedBack,
  front: UiSprite::BossRedFront,
  empty: 0x30_0C_0A,
  fill: 0xE8_30_28,
  edge: 0x7A_18_10,
};

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a bar of one colour is drawn: with the pictures of the pack, and in
/// flat colours, 0xRRGGBB, where it has none.
#[derive(Clone, Copy, Debug)]
struct BarArt {
  /// The picture of the empty bar.
  back: UiSprite,
  /// The picture of the filled bar.
  front: UiSprite,
  /// The colour of the empty bar.
  empty: u32,
  /// The colour of the filled bar.
  fill: u32,
  /// The colour of the edge of the filled bar.
  edge: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Draws `bars` at the top of the canvas, the first one uppermost, each with
/// its name over it. Returns the units from the top of the canvas that they
/// take: what is drawn further down lies free of them, and so it stays while
/// a piece falls off a bar.
pub(crate) fn draw(gui: &mut GuiPainter<'_>, bars: &[BossBar]) -> i32 {
  let (wide, _) = gui.canvas();
  let left = (wide - WIDTH) / 2;
  let mut down = 0;
  for bar in bars {
    let x = (wide - text_span(&bar.name, 1)) / 2;
    gui.text(x, NAME_TOP + down, &bar.name, NAME_RGB, true, 1);
    draw_bar(gui, (left, BAR_TOP + down), bar);
    down += PITCH;
  }
  if bars.is_empty() {
    0
  } else {
    down + NAME_TOP
  }
}

/// Draws the one bar `bar` with its top left at `at`.
fn draw_bar(gui: &mut GuiPainter<'_>, at: (i32, i32), bar: &BossBar) {
  let (x, y) = at;
  match bar.look {
    BossBarLook::Locked { studs, lock } => {
      draw_locked(gui, at, bar, (studs, lock));
    }
    BossBarLook::Pieces { left, falls } => {
      draw_pieces(gui, at, bar, (left, falls));
    }
    BossBarLook::Crystal => draw_filled(gui, at, &CRYSTAL_BAR, bar),
    BossBarLook::Clock { trembles } => {
      // It runs down by a unit each two or three ticks, and goes to and fro
      // with that, so its trembling costs no painting of its own.
      let aside = i32::from(trembles && bar.filled % 2 != 0);
      draw_filled(gui, (x + aside, y), &CLOCK_BAR, bar);
    }
  }
}

/// Draws a bar in the look `art` that is filled from its left edge.
fn draw_filled(
  gui: &mut GuiPainter<'_>,
  at: (i32, i32),
  art: &BarArt,
  bar: &BossBar,
) {
  draw_empty(gui, at, art, 0..WIDTH);
  let filled = 0..bar.filled.clamp(0, WIDTH);
  draw_full(gui, at, art, filled, bar.flash);
}

/// Draws hers in phase one: steel with its studs, of which `studs` has a bit
/// for each that is lit, and the padlock.
///
/// `lock` is 0 for the padlock in its place, 1 for one that has jumped up by
/// a unit, or hangs open there, and more for one that has fallen: 2 for a
/// unit, and so on. While the bar fills for the first time a stud and the
/// padlock are there as soon as it has come past them.
fn draw_locked(
  gui: &mut GuiPainter<'_>,
  at: (i32, i32),
  bar: &BossBar,
  (studs, lock): (u8, u8),
) {
  let floor = at.1 + ROOM;
  let (x, y) = (at.0, at.1 - i32::from(bar.flash >= JUMPS_AT));
  draw_filled(gui, (x, y), &STEEL_BAR, bar);
  for (k, middle) in STUDS.iter().enumerate() {
    if bar.filled <= middle + STUD_REACH {
      continue;
    }
    let lit = (studs >> k) & 1 == 1;
    let rows = if lit { &STUD_LIT } else { &STUD_OUT };
    draw_mask(gui, (x + middle - STUD_REACH, y), rows, (floor, 1.0));
  }
  let fallen = match lock {
    0 => 0,
    1 => -1,
    more => i32::from(more) - 1,
  };
  if bar.filled < LOCK_LEFT + LOCK_WIDTH || fallen > FALL {
    return;
  }
  let corner = (x + LOCK_LEFT, y - LOCK_RISE + fallen);
  draw_mask(gui, corner, &PADLOCK, (floor, left_of(fallen)));
}

/// Draws hers in phase two: `left` pieces of her heart, and where the others
/// were the empty bar. Of these the ones that lie within `BossBar::filled`
/// have just been lost, and are white and `falls` units under their place.
/// An arrow that rings on her makes this bar jump as it does the steel one.
fn draw_pieces(
  gui: &mut GuiPainter<'_>,
  at: (i32, i32),
  bar: &BossBar,
  (left, falls): (u8, u8),
) {
  let floor = at.1 + ROOM;
  let (x, y) = (at.0, at.1 - i32::from(bar.flash >= JUMPS_AT));
  let at = (x, y);
  let fallen = i32::from(falls);
  for (k, ends) in EDGES.windows(2).enumerate() {
    let span = ends[0] + 1..ends[1] - 1;
    if k < usize::from(left) {
      draw_full(gui, at, &HEART_BAR, span, bar.flash);
      continue;
    }
    draw_empty(gui, at, &HEART_BAR, span.clone());
    if (1..=FALL).contains(&fallen) && ends[1] <= bar.filled {
      let top = y + fallen;
      let high = HEIGHT.min(floor - top);
      let ink = faded(WHITE, left_of(fallen));
      let r = (x + span.start, top, span.end - span.start, high);
      gui.fill(r, ink);
    }
  }
}

/// How much is left to see of something that has fallen `fallen` units, 0 to
/// 1. It thins on its way, and is all there in its place and over it.
fn left_of(fallen: i32) -> f32 {
  1.0 - fallen.max(0) as f32 / (FALL + 1) as f32
}

/// The units `span` of the empty bar in the look `art`, which lies at `at`.
fn draw_empty(
  gui: &mut GuiPainter<'_>,
  at: (i32, i32),
  art: &BarArt,
  span: Range<i32>,
) {
  match gui.ui_sprite(art.back) {
    Some(image) => gui.blit_fit_span(at, image, (WIDTH, HEIGHT), span),
    None => draw_flat(gui, at, span, (GAP, art.empty)),
  }
}

/// The units `span` of the filled bar in the look `art`, which lies at `at`,
/// lit by `flash`, 0 to 3.
fn draw_full(
  gui: &mut GuiPainter<'_>,
  at: (i32, i32),
  art: &BarArt,
  span: Range<i32>,
  flash: u8,
) {
  if span.is_empty() {
    return;
  }
  let (from, long) = (span.start, span.end - span.start);
  match gui.ui_sprite(art.front) {
    Some(image) => gui.blit_fit_span(at, image, (WIDTH, HEIGHT), span),
    None => draw_flat(gui, at, span, (art.edge, art.fill)),
  }
  let shine = SHINE[usize::from(flash).min(SHINE.len() - 1)];
  gui.fill((at.0 + from, at.1, long, HEIGHT), (shine << 24) | WHITE);
}

/// A flat bar over the units `span` from `at` on: the edge in the first of
/// `inks` and the middle in the second.
fn draw_flat(
  gui: &mut GuiPainter<'_>,
  at: (i32, i32),
  span: Range<i32>,
  inks: (u32, u32),
) {
  let (x, long) = (at.0 + span.start, span.end - span.start);
  gui.fill((x, at.1, long, HEIGHT), OPAQUE | inks.0);
  if long > 2 {
    let middle = (x + 1, at.1 + 1, long - 2, HEIGHT - 2);
    gui.fill(middle, OPAQUE | inks.1);
  }
}

/// Draws `rows`, a sign for each unit, with their top left at `at`. `cut` is
/// the unit of the canvas from which on nothing is drawn, and how much of
/// the drawing is there, 0 to 1.
fn draw_mask(
  gui: &mut GuiPainter<'_>,
  at: (i32, i32),
  rows: &[&str],
  cut: (i32, f32),
) {
  let (floor, share) = cut;
  for (y, row) in (at.1..floor).zip(rows) {
    for (x, sign) in (at.0..).zip(row.chars()) {
      if let Some(ink) = inked(sign) {
        gui.fill((x, y, 1, 1), faded(ink, share));
      }
    }
  }
}

/// The colour `rgb` with the alpha `share`, 0 to 1.
fn faded(rgb: u32, share: f32) -> u32 {
  let alpha = (share.clamp(0.0, 1.0) * 255.0).round() as u32;
  (alpha << 24) | rgb
}

/// The colour that a sign of a drawing stands for, 0xRRGGBB, or `None` for
/// the dot, at which there is nothing.
///
/// # Panics
///
/// When no drawing has such a sign.
fn inked(sign: char) -> Option<u32> {
  match sign {
    '.' => None,
    '#' => Some(GAP),
    'o' => Some(LIT),
    'w' => Some(WHITE),
    'x' => Some(OUT),
    's' => Some(STEEL),
    'e' => Some(STEEL_EDGE),
    other => panic!("the drawings of the bars have no sign {other:?}"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_content::Content;

  use crate::entity_model::EntityModel;
  use crate::framebuffer::Framebuffer;
  use crate::gui_skin::{atlas_of, png_of};
  use crate::overlay::Overlay;
  use crate::sky_renderer::SkyRenderer;
  use crate::texture_atlas::TextureAtlas;

  /// The size of the overlay of `painted` in pixels. The bars lie from the
  /// column 9 to the column 190 of it.
  const SIZE: (u32, u32) = (200, 64);

  /// The column at which the bars begin.
  const LEFT: i32 = 9;

  /// The overlay that `bars` leave at one pixel a unit with the pictures of
  /// `atlas`, and the units that they take.
  fn painted(bars: &[BossBar], atlas: &TextureAtlas) -> (Overlay, i32) {
    let content = Content::get();
    let (sky, models) = (SkyRenderer::new(false), EntityModel::new(content));
    let mut overlay = Overlay::new(SIZE.0, SIZE.1);
    let mut sky_frame = Framebuffer::new(0, 0);
    let mut gui = GuiPainter::new(
      &mut overlay,
      &mut sky_frame,
      1,
      content,
      &sky,
      &models,
      atlas,
    );
    let taken = draw(&mut gui, bars);
    (overlay, taken)
  }

  /// The texel of `overlay` at the unit `unit` of the bars and in the row
  /// `y`, 0 where nothing is painted.
  fn at(overlay: &Overlay, unit: i32, y: i32) -> u32 {
    overlay.texel((y * SIZE.0 as i32 + LEFT + unit) as usize)
  }

  /// A bar with this look that is filled up to `filled`, without a name.
  fn bar(look: BossBarLook, filled: i32, flash: u8) -> BossBar {
    BossBar {
      name: String::new(),
      look,
      filled,
      flash,
    }
  }

  /// The box of `overlay` from the unit `from` and the row `top` on, `wide`
  /// by `high`, one sign for each texel.
  fn drawing(
    overlay: &Overlay,
    (from, top): (i32, i32),
    (wide, high): (i32, i32),
  ) -> Vec<String> {
    let sign = |texel: u32| match texel & WHITE {
      _ if texel >> 24 == 0 => '.',
      GAP => '#',
      LIT => 'o',
      WHITE => 'w',
      OUT => 'x',
      STEEL => 's',
      STEEL_EDGE => 'e',
      _ => '?',
    };
    (top..top + high)
      .map(|y| {
        (from..from + wide).map(|x| sign(at(overlay, x, y))).collect()
      })
      .collect()
  }

  /// The atlas of a pack that has a picture of one colour for each bar, and
  /// these colours in the order of the four bars, empty and full.
  fn bar_pack(name: &str) -> (TextureAtlas, [u32; 8]) {
    let arts = [STEEL_BAR, HEART_BAR, CRYSTAL_BAR, CLOCK_BAR];
    let sprites = arts.map(|art| [art.back, art.front]);
    let inks: [u32; 8] =
      std::array::from_fn(|k| 0xFF_00_00_40 + 0x10_10_00 * k as u32);
    let files: Vec<(&str, Vec<u8>)> = sprites
      .iter()
      .flatten()
      .zip(inks)
      .map(|(sprite, ink)| (sprite.path(), png_of(364, 10, |_, _| ink)))
      .collect();
    (atlas_of(name, &files), inks)
  }

  #[test]
  fn r646_the_drawings_of_the_bar_are_those_of_the_design() {
    let atlas = TextureAtlas::build(Content::get());
    let look = BossBarLook::Locked {
      studs: 0b1110,
      lock: 0,
    };
    let (overlay, _) = painted(&[bar(look, 182, 0)], &atlas);
    let seen = |unit: i32| drawing(&overlay, (unit, BAR_TOP), (7, 5));
    // The first tower is gone, the last one stands. A stud lies on the steel
    // with a dark edge round it.
    assert_eq!(
      seen(20),
      ["eee#eee", "ss#x#ss", "s#xxx#s", "ss#x#ss", "eee#eee"]
    );
    assert_eq!(
      seen(156),
      ["eee#eee", "ss#o#ss", "s#owo#s", "ss#o#ss", "eee#eee"]
    );
    // The padlock begins two units over the bar and ends two under it.
    assert_eq!(
      drawing(&overlay, (85, BAR_TOP - 3), (11, 11)),
      [
        "...........",
        "...sssss...",
        "..ss...ss..",
        "eeeeeeeeeee",
        "ssesssssess",
        "seeeeeeeees",
        "sesss#ssses",
        "eesss#sssee",
        ".essssssse.",
        "..eeeeeee..",
        "...........",
      ]
    );
    // Without the second row of its bow it has the shape that the design
    // draws. The design calls it nine units high and draws eight rows.
    let drawn = [
      "..#####..",
      ".##...##.",
      ".#.....#.",
      "#########",
      "####o####",
      "####o####",
      "#########",
      ".#######.",
    ];
    let mut mine = PADLOCK.to_vec();
    mine.remove(3);
    let shape = |row: &str| -> String {
      let sign = |sign: char| match sign {
        '.' => '.',
        '#' => 'o',
        _ => '#',
      };
      row.chars().map(sign).collect()
    };
    let mine: Vec<String> = mine.into_iter().map(shape).collect();
    assert_eq!(mine, drawn);
  }

  #[test]
  fn r646_six_pieces_with_two_units_between_them_in_both_packs() {
    let plain = TextureAtlas::build(Content::get());
    let (pack, inks) = bar_pack("r646_pieces");
    for left in 0..=6_u8 {
      let look = BossBarLook::Pieces { left, falls: 0 };
      let filled = EDGES[usize::from(left)];
      let bars = [bar(look, filled, 0)];
      for (atlas, full, empty) in [
        (&plain, OPAQUE | HEART_BAR.fill, OPAQUE | HEART_BAR.empty),
        (&pack, inks[3], inks[2]),
      ] {
        let (overlay, _) = painted(&bars, atlas);
        for (k, ends) in EDGES.windows(2).enumerate() {
          let middle = BAR_TOP + 2;
          let want = if k < usize::from(left) { full } else { empty };
          // From the second to the last but one: the outermost units are
          // the edge of a flat piece.
          for unit in ends[0] + 2..ends[1] - 2 {
            assert_eq!(at(&overlay, unit, middle), want, "{left}: {unit}");
          }
          for unit in [ends[0] + 1, ends[1] - 2] {
            assert_ne!(at(&overlay, unit, middle), 0, "{left}: {unit}");
          }
          for unit in [ends[0], ends[1] - 1] {
            for y in BAR_TOP..BAR_TOP + HEIGHT {
              assert_eq!(at(&overlay, unit, y), 0, "{left}: a gap, {unit}");
            }
          }
        }
        assert_eq!(at(&overlay, 40, BAR_TOP + HEIGHT), 0, "under it");
      }
    }
  }

  #[test]
  fn r646_a_lost_piece_turns_white_and_falls() {
    let atlas = TextureAtlas::build(Content::get());
    let row = |overlay: &Overlay, unit: i32| -> Vec<i32> {
      let white = |y: &i32| {
        let texel = at(overlay, unit, *y);
        texel >> 24 > 0 && ((texel >> 8) & 0xFF) > 0x18
      };
      (0..SIZE.1 as i32).filter(white).collect()
    };
    // The fourth piece is lost, and the sixth was lost long ago.
    let look = |falls: u8| BossBarLook::Pieces { left: 3, falls };
    let (overlay, _) = painted(&[bar(look(2), 121, 0)], &atlas);
    assert_eq!(row(&overlay, 100), [14, 15, 16, 17, 18]);
    assert!(row(&overlay, 170).is_empty(), "the last one does not fall");
    assert!(row(&overlay, 130).is_empty(), "and the fifth does not");
    // It is cut where the room of the bar ends, and then it is gone.
    let (overlay, taken) = painted(&[bar(look(8), 121, 0)], &atlas);
    assert_eq!(taken, 21);
    assert_eq!(row(&overlay, 100), [20]);
    let (overlay, _) = painted(&[bar(look(9), 121, 0)], &atlas);
    assert!(row(&overlay, 100).is_empty());
    // By a blow of the hand all that was left falls at once.
    let burst = BossBarLook::Pieces { left: 0, falls: 1 };
    let (overlay, _) = painted(&[bar(burst, 152, 0)], &atlas);
    for unit in [10, 40, 70, 100, 130] {
      assert_eq!(row(&overlay, unit), [13, 14, 15, 16, 17], "{unit}");
    }
    assert!(row(&overlay, 170).is_empty());
  }

  #[test]
  fn r646_the_padlock_hangs_open_jumps_and_falls_off() {
    let atlas = TextureAtlas::build(Content::get());
    // The row of the canvas in which the top of the padlock is.
    let top = |lock: u8, filled: i32, flash: u8| -> Option<i32> {
      let look = BossBarLook::Locked { studs: 15, lock };
      let (overlay, taken) = painted(&[bar(look, filled, flash)], &atlas);
      for y in taken..SIZE.1 as i32 {
        assert_eq!(at(&overlay, 90, y), 0, "{lock} hangs in the row {y}");
      }
      // The keyhole is the only place of its dark ink in that column.
      let hole = |y: &i32| at(&overlay, 90, *y) & WHITE == GAP;
      (0..SIZE.1 as i32).find(hole).map(|y| y - 5)
    };
    assert_eq!(top(0, 182, 0), Some(10), "two units over the bar");
    assert_eq!(top(1, 182, 0), Some(9));
    assert_eq!(top(0, 182, 3), Some(9), "the bar jumps with it");
    assert_eq!(top(0, 182, 2), Some(10));
    assert_eq!(top(0, 94, 0), None, "the bar has not come so far");
    assert_eq!(top(0, 95, 0), Some(10));
    // It thins as it falls, so its ink is no longer looked for.
    assert_eq!(top(10, 182, 0), None, "it is gone");
    assert_eq!((left_of(-1), left_of(0)), (1.0, 1.0));
    assert!(left_of(4) < left_of(1) && left_of(FALL) > 0.0);
  }

  #[test]
  fn r646_a_crystal_is_violet_and_red_while_its_time_runs_down() {
    let plain = TextureAtlas::build(Content::get());
    let (pack, inks) = bar_pack("r646_crystals");
    let clock = |trembles| BossBarLook::Clock { trembles };
    for (look, art, first) in [
      (BossBarLook::Crystal, CRYSTAL_BAR, 4),
      (clock(false), CLOCK_BAR, 6),
    ] {
      let (overlay, _) = painted(&[bar(look, 100, 0)], &plain);
      assert_eq!(at(&overlay, 50, BAR_TOP + 2), OPAQUE | art.fill);
      assert_eq!(at(&overlay, 150, BAR_TOP + 2), OPAQUE | art.empty);
      let (overlay, _) = painted(&[bar(look, 100, 0)], &pack);
      let row = |unit| at(&overlay, unit, BAR_TOP);
      assert_eq!((row(0), row(99)), (inks[first + 1], inks[first + 1]));
      assert_eq!((row(100), row(181)), (inks[first], inks[first]));
      assert_eq!((row(-1), row(182)), (0, 0));
    }
    // It trembles by a unit with each unit that it loses.
    let edge = |filled: i32, trembles: bool| {
      let (overlay, _) = painted(&[bar(clock(trembles), filled, 0)], &pack);
      at(&overlay, 0, BAR_TOP) == 0
    };
    assert_eq!((edge(41, true), edge(40, true)), (true, false));
    assert_eq!((edge(41, false), edge(40, false)), (false, false));
    // An empty one is no reason to end the game.
    painted(&[bar(clock(true), 0, 3)], &plain);
  }

  #[test]
  fn r646_a_lit_bar_is_whiter_the_nearer_the_blow() {
    let atlas = TextureAtlas::build(Content::get());
    let look = BossBarLook::Pieces { left: 6, falls: 0 };
    let green = |flash: u8| {
      let (overlay, _) = painted(&[bar(look, 182, flash)], &atlas);
      (at(&overlay, 15, BAR_TOP + 2) >> 8) & 0xFF
    };
    let steps: Vec<u32> = (0..=3).map(green).collect();
    assert!(steps.windows(2).all(|two| two[0] < two[1]), "{steps:?}");
    assert_eq!(green(200), steps[3], "3 is the most");
  }

  #[test]
  fn r646_the_pieces_jump_when_an_arrow_rings_and_not_at_a_beat() {
    let atlas = TextureAtlas::build(Content::get());
    // The rows of a unit of the first piece, of one that was lost long ago,
    // and of the fifth one, which falls.
    let rows = |falls: u8, flash: u8| -> [Vec<i32>; 3] {
      let look = BossBarLook::Pieces { left: 4, falls };
      let (overlay, taken) = painted(&[bar(look, 152, flash)], &atlas);
      assert_eq!(taken, 21, "what lies under it stays where it is");
      [15, 170, 140].map(|unit| {
        let there = |y: &i32| at(&overlay, unit, *y) != 0;
        (0..SIZE.1 as i32).filter(there).collect()
      })
    };
    let five = |top: i32| -> Vec<i32> { (top..top + 5).collect() };
    for beat in 0..=2 {
      assert_eq!(rows(0, beat), [five(12), five(12), five(12)], "{beat}");
    }
    assert_eq!(rows(0, 3), [five(11), five(11), five(11)]);
    // A piece that falls goes with it, and is cut in the same row as ever.
    assert_eq!(rows(8, 2)[2], [12, 13, 14, 15, 16, 20]);
    assert_eq!(rows(8, 3)[2], [11, 12, 13, 14, 15, 19, 20]);
  }

  #[test]
  fn r646_the_rows_lie_19_units_apart_and_say_what_they_take() {
    let atlas = TextureAtlas::build(Content::get());
    let steel = BossBarLook::Locked { studs: 15, lock: 0 };
    let mut hers = bar(steel, 182, 0);
    hers.name = "Ender Dragon".to_owned();
    let mut its = bar(BossBarLook::Crystal, 182, 0);
    its.name = "End Crystal".to_owned();
    assert_eq!(painted(&[], &atlas).1, 0);
    assert_eq!(painted(std::slice::from_ref(&hers), &atlas).1, 21);
    let (overlay, taken) = painted(&[hers, its], &atlas);
    assert_eq!(taken, 40);
    let violet = OPAQUE | CRYSTAL_BAR.fill;
    assert_eq!(at(&overlay, 50, BAR_TOP + PITCH + 2), violet);
    let rows: Vec<i32> = (0..SIZE.1 as i32)
      .filter(|&y| (0..WIDTH).any(|unit| at(&overlay, unit, y) != 0))
      .collect();
    assert_eq!(rows.first(), Some(&NAME_TOP));
    assert!(rows.last().is_some_and(|&last| last < taken), "{rows:?}");
  }
}
