//! The picture of a wing gate (R632): a pair of spread wings over the whole
//! of it, inlaid in pale gold and magenta on dark metal, with a round heart
//! of violet light on the seam, and the frame round it.
//!
//! The picture is here as letters, one for each texel, and `INKS` gives the
//! colours of each letter asleep and awake. It is one leaf, the one at the
//! right hand; the other is its mirror image, so the two always meet. A
//! letter that has no colour awake is metal: it takes the light of the place
//! and never glows.
//!
//! What glows lies in tiles of its own, clear where the metal is. The gate
//! draws them with full light, so that the lines shine in the dark while the
//! metal between them stays dark (`wing_gate.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::LazyLock;

use crate::texture_atlas::TILE_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The letters of the pictures, each with its colour asleep and, where it
/// glows, its colour awake, as 0xRRGGBB (own art, R632). This is the place
/// to change the colours of a gate.
static INKS: [(u8, u32, Option<u32>); 22] = [
  // The seam, and the metal from dark to bright.
  (b'.', 0x07_06_0A, None),
  (b'a', 0x12_0F_1A, None),
  (b'b', 0x18_14_23, None),
  (b'c', 0x1F_1A_2D, None),
  (b'd', 0x27_20_37, None),
  (b'e', 0x30_27_42, None),
  (b'f', 0x3A_2F_4F, None),
  // The glazed feathers of the middle row, from dark to bright.
  (b'p', 0x1E_10_28, Some(0x2C_0C_40)),
  (b'q', 0x29_16_34, Some(0x45_14_59)),
  (b'r', 0x35_1C_40, Some(0x60_1E_74)),
  (b's', 0x42_23_4C, Some(0x7E_2A_8F)),
  (b't', 0x51_2B_5B, Some(0x9C_38_AB)),
  // The gold of the lines, from the faint edge of one to its core.
  (b'1', 0x45_3B_3B, Some(0x6B_55_60)),
  (b'2', 0x6F_60_48, Some(0xB5_9C_78)),
  (b'3', 0xA2_8E_66, Some(0xFF_E8_A8)),
  (b'4', 0xCD_BB_8E, Some(0xFF_FB_E4)),
  // The magenta of the quills.
  (b'm', 0x4A_24_48, Some(0x8C_32_88)),
  (b'n', 0x7A_34_72, Some(0xFF_5C_E0)),
  // The light of the heart, from its middle outward.
  (b'w', 0x6E_56_9C, Some(0xFF_F8_FF)),
  (b'x', 0x5C_46_86, Some(0xE6_C4_FF)),
  (b'y', 0x4A_38_70, Some(0xC0_84_FF)),
  (b'z', 0x38_2A_58, Some(0x98_50_F0)),
];

/// How wide a leaf is, in texels: a cell and a half.
pub(crate) const LEAF_WIDE: usize = 48;

/// How high a leaf is, in texels: three cells.
pub(crate) const LEAF_HIGH: usize = 96;

/// The texels of a leaf that lie in the middle column of the gate, which the
/// two leaves share.
pub(crate) const LEAF_INNER: usize = 16;

/// The texel of a leaf from which the light runs, as (across, down): the
/// middle of the heart.
const HEART: (i32, i32) = (0, 44);

// The tiles of a wing gate, by their roles (R632). The first six are the
// leaf at the right hand, asleep, row by row from the top: the cell of the
// middle column, whose left half is the mirror image of its right half, and
// then the cell beside it.

/// The first of the six tiles of what glows in the leaf, in the same order.
pub(crate) const GATE_GLOW: usize = 6;

/// The tile of the parts of the frame, asleep (`FRAME`).
pub(crate) const GATE_FRAME: usize = 12;

/// The tile of what glows in the parts of the frame.
pub(crate) const GATE_FRAME_GLOW: usize = 13;

/// The tile of plain metal, for the sides of the frame.
pub(crate) const GATE_METAL: usize = 14;

/// What the light of a texel costs on its way, for a straight step and for
/// a slanting one: nearly 1 to the square root of 2.
const STEPS: (u32, u32) = (5, 7);

/// The leaf at the right hand of one who looks at the gate, from its top row
/// down, with the seam at the left (own art, R632). Each letter is one of
/// `INKS`.
static LEAF: [&str; LEAF_HIGH] = [
  ".bbbbbaaaaaabbbbbbaaaaaaabbbbbbbbaaaaaaaaaaabbbb",
  ".bbbbaaaaaaabbbbbaaaaaaaabbbbbbbaaaaaaaaaaabbbbb",
  ".bbbbaaaaaabbbbbbaaaaaaabbbbbbbbaaaaaaaaaabb12bb",
  ".bbbbaaaaaabbbbbbaaaaaaabbbbbbbaaaaaaaaaabb232bb",
  ".bbbbaaaaaabbbbbaaaaaaabbbbbbbaaaaaaaaaab2333bbb",
  ".bbbbaaaaabbbbbbaaaaaabbbbbbbaaaaaaaaaa2331f33bb",
  ".bbbbaaaaabbbbbaaaaaaabbbbbbbaaaaaaa23332fee13bb",
  ".bbbbaaaaabbbbbaaaaaabbbbbbbaaaa1233331feeed13ba",
  ".bbbaaaaaabbbbbaaaaaabbbbbb123333333ffeeeddd23aa",
  ".bbbaaaaabbbbbaaaaaabb123444333322331eedddcc31aa",
  ".bbbaaaaabbbbbaaaaa1344433331tsssss32ddcccb23aaa",
  ".bbbaaaaabbbbaaaa33443332133ssssrrr23211b133aaaa",
  ".bbbaaaaabbbbaa2344331eeee23rrrrrrr233333332aaaa",
  ".bbbaaaabbbba134432nnnnndc32qqqqqqq32fff12333aaa",
  ".bbbaaaabbbb234331emmmccbb31ppppppp31eeeeeff33aa",
  ".bbbaaaabbb234333321cbbaaa3321pppp23nnnddeeee31a",
  ".bbaaaaabb13432f123332aaa13133321231cmmnnmddd32a",
  ".bbaaaabbb3432emnmef2332133sst23332bbbbcccccd32b",
  ".bbaaaabb344332ccnnmee1333rrssss1331aabbbbbcc32b",
  ".bbaaaab2343f1331ccnndee132qrrrsss232aaaaaab23bb",
  ".bbaaabb3432dee232bbmnnde23qqqrrrss3332aaaa23bbb",
  ".bbaaab34432cmne132abbmcd23ppqqqrrr3223322331bbb",
  ".bbaaa1343233cmnef32aabbc3331pppqqr32ef2333bbbbb",
  ".bbaaa3443ef32cmnef32aaa13s232pppp23neef1331bbbb",
  ".aaaaa343ddef31bnnef32aa32ss132pp131mnmeef232bba",
  ".aaaa23431cne13bbnnef3233rrss133332bccnneef131aa",
  ".aaaa34323bmne33bbnme1332qrrsst3333bbccmndee23aa",
  ".aaa1343e33cnmf31bbnde233pqqrsst3333abbccddee3aa",
  ".aaa3442ef3bcne13abcmde333pqqrsst3233abbbccdd3aa",
  ".aaa3431ne32bnne32abcde3233pqqrrs23f33aabbccc3aa",
  ".aa13432mm13bcne13aabcd31t32pqqrrs3ef33aaabb33aa",
  ".aa24433cne31bnme32aab33ss13ppqqrr3mef3322332aab",
  ".aa34323cne22bcne13a133qrss23ppqq13nnef33321bbbb",
  ".aa34213bnm13abnme33332qrrst33pp232dnmef33bbbbbb",
  ".a2441a3bnnf31bmne13s13pqrrs133333bcdnmef33bbbbb",
  ".a243aa31mne32abcde31s32qqrss23mf32bcdneef32bbbb",
  "321a2aa31cne23abcde32s13pqrrst32e131bcdnee13bbbb",
  "23341aa31bne13aabce31ss32pqrrs13nf23bbcddee32bbb",
  ".aa231a31bnmf3aabc23rrs13pqqrss3nmf32bbcdde23aaa",
  "zzaa23121bmme3212331qrss32pqrrs32nef31bbcdd13aaa",
  "yyzza23a1bmne3333232qrrs23ppqrs22nnf23abccd13aaa",
  "xxyzaa31aacde23rrs23qqrst32pqqr32dnmf332bb133aaa",
  "wxxyza32aacde23qrs13pqrrs23211231cmnef3333331aaa",
  "wwxyza23aabde32qrss32qqrst3333332ccnmf23aaaaaaaa",
  "wwxyza23aabc232qrrs23pqrss33mne13bcdnef32bbbbbbb",
  "wxxyza322333333qqrs13pqqrs13cnnf32ccmme13bbbbbbb",
  "xxyzaa313322s13pqrst31pqrss31mne13bcdnef33bbbbbb",
  "yyzza23a31qrst3pqrss32pqrrs32cnnf32bcdee13bbbbbb",
  "zzaa231a31qrst3pqrrs23pqqrs22cmne13bccdef32bbbbb",
  ".aa231aa31qrss31qqrs131pqrs33cdnmf32bcdde32bbbbb",
  "23331aaa31qrss32pqrst331qrr33bcmne231bcde23aaaaa",
  "321aaaaa31qrrs32pqrss333323332cdnef331ccd23aaaaa",
  ".aaaaaaa31qrrs22pqrrs233233e23bcmnf23331c32aaaaa",
  ".aaaaaaa3pqrrs23pqqrs233cdnmf31cdnef3233331aaaaa",
  ".aaaaaaa3pqqrs23ppqrs133bcnnf32bcnmf33baa1aaaaaa",
  "3aaaaaa13pqqrs13ppqrs1331cmne23bcdne13bbbbaaaaaa",
  "32aaaaa13pqqrs131pqrs1332cdnef31ccnef32bbbbbbbaa",
  "33aaaaa13ppqrs133pqrs3223bcnmf32bcdee23bbbbbbbbb",
  ".33aaaa23ppqrs13331q13e13bcmne23bcdde13bbbbbbbbb",
  "x132aaa23ppqrs13f3333nef31cdnef31bcdef31bbbbbbbb",
  "xy33aaa23ppqrs13f3221nmf32bcnmf33bcdee31bbbbbbbb",
  "x132aaa23ppqrs23f22bcnmf33bcmme233ccde31aaabbbbb",
  ".33aaaa13pqqrs32e23bcnne23bcdne1332cdd3aaaaaabbb",
  "33aaaaaa33qqrs3me23bcmne13bccnef3233123aaaaaaaaa",
  "32abbaaaa32qr32ne13bcmnef31bcnef32b2332aaaaaaaaa",
  "2aabbbaaa13332mne13bbcnef32bcmme23bbb1aaaaaaaaaa",
  ".aabbbaaaa231cmne13abcnef32bcdde13bbbbbaaaaaaaaa",
  "1aabbbaaaa23bcmnef3abcnme23bccdef31bbbbbaaaaaaaa",
  "3aabbbaaaa22bcmnef3abcnme231bcdef31bbbbbbbaaaaaa",
  "33aabbbaaa32bbmnef31bcmme132bcdee31bbbbbbbbbaaaa",
  ".31abbbaaa32bbmnef31bcmnef33bcdde31bbbbbbbbbbbaa",
  "x23abbbaaa32bbcnef31bbcnef333ccde3aabbbbbbbbbbba",
  "x23abbbaaa31bbcnef31bbcnef3232cd13aaabbbbbbbbbbb",
  ".31abbbbaa31abcnef32abcnef32132d32aaaaabbbbbbbbb",
  "33aabbbbaa31abcnef32abcdef32b1333aaaaaaabbbbbbbb",
  "3aaabbbbaa3aabcnef33abcdee23bbb21aaaaaaaabbbbbbb",
  ".aaabbbbb13aabcnef33abcdee23bbbbaaaaaaaaaaabbbbb",
  ".aaaabbbb13aabcnef331bcdde23bbbbbaaaaaaaaaaabbbb",
  "2aaaabbbb13aabcnef333bcdde32bbbbbbaaaaaaaaaaabbb",
  "31aaabbbb13aabcmef323bcdde31bbbbbbbaaaaaaaaaaabb",
  "x3aaabbbb13abbcdef3133cdd23abbbbbbbbaaaaaaaaaaaa",
  "x32aabbbb13abbcdef31b32cd32aabbbbbbbbaaaaaaaaaaa",
  "x3aaabbbbb3abbcdef31b13223aaaabbbbbbbbaaaaaaaaaa",
  "31aaabbbbb31bccdef3bbb133aaaaabbbbbbbbbaaaaaaaaa",
  "2aaaaabbbb32bccde23bbbbaaaaaaaabbbbbbbbbaaaaaaaa",
  ".aaaaabbbb23bcdde32bbbbbaaaaaaaabbbbbbbbbaaaaaaa",
  ".aaaaabbbbb31cdd13bbbbbbaaaaaaaaabbbbbbbbbaaaaaa",
  ".aaaaabbbbb23cde32bbbbbbbaaaaaaaaabbbbbbbbbaaaaa",
  ".aaaaabbbbbb32d33aabbbbbbbaaaaaaaabbbbbbbbbbaaaa",
  ".aaaaabbbbbb1333aaabbbbbbbaaaaaaaaabbbbbbbbbbaaa",
  ".aaaaabbbbbba22aaaabbbbbbbbaaaaaaaaabbbbbbbbbbaa",
  ".aaaaabbbbbbbaaaaaaabbbbbbbaaaaaaaaaabbbbbbbbbba",
  ".aaaaaabbbbbbaaaaaaabbbbbbbbaaaaaaaaabbbbbbbbbbb",
  ".aaaaaabbbbbbaaaaaaaabbbbbbbaaaaaaaaaabbbbbbbbbb",
  ".aaaaaabbbbbbaaaaaaaabbbbbbbbaaaaaaaaaabbbbbbbbb",
  ".aaaaaabbbbbbbaaaaaaaabbbbbbbbaaaaaaaaaabbbbbbbb",
];

/// The parts of the frame, in one tile (own art, R632). At the left is the
/// strip of its posts, with the side of the opening at the left and one gem
/// in the middle. Right of it are the stone of its corners, the white of the
/// spark that runs ahead of the light, the edge of a leaf, and at the bottom
/// the stone over the middle of the gate. `wing_gate.rs` says where.
static FRAME: [&str; TILE_SIDE as usize] = [
  ".edc23cde.bb............bbwwwwww",
  ".edc23cde.bb.eeeeeeeeee.bbwwwwww",
  ".edc23cde.bb.e23333332e.bbwwwwww",
  ".edc23cde.bb.e3cccccc3e.bbwwwwww",
  ".edc23cde.bb.e3cc22cc3e.bbwwwwww",
  ".edc23cde.bb.e3c2nn2c3e.bbwwwwww",
  ".edc23cde.bb.e3c2nn2c3e.bbbbbbbb",
  ".edc23cde.bb.e3cc22cc3e.bbbbbbbb",
  ".edc23cde.bb.e3cccccc3e.acdyydca",
  ".edc23cde.bb.e23333332e.acdyydca",
  ".edc23cde.bb.eeeeeeeeee.acdyydca",
  ".ed2332de.bb............acdyydca",
  ".e23nn32e.bbbbbbbbbbbbbbbbbbbbbb",
  ".23nyyn32.bbbbbbbbbbbbbbbbbbbbbb",
  "23nyxxyn32bbbbbbbbbbbbbbbbbbbbbb",
  "3nyxwwxyn3bbbbbbbbbbbbbbbbbbbbbb",
  "3nyxwwxyn3bbbbbb.....a2332a.....",
  "23nyxxyn32bbbbbb.cca43322334acc.",
  ".23nyyn32.bbbbbb.ca32aaaaaa23ac.",
  ".e23nn32e.bbbbbb.a32aazzzzaa23a.",
  ".ed2332de.bbbbbb.32azzyyyyzza23.",
  ".edc23cde.bbbbbba3aazyxxxxyzaa3a",
  ".edc23cde.bbbbbb23azyxxwwxxyza32",
  ".edc23cde.bbbbbb32azyxwwwwxyza23",
  ".edc23cde.bbbbbb32azyxwwwwxyza23",
  ".edc23cde.bbbbbb23azyxxwwxxyza32",
  ".edc23cde.bbbbbba3aazyxxxxyzaa3a",
  ".edc23cde.bbbbbb.32azzyyyyzza23.",
  ".edc23cde.bbbbbb.a32aazzzzaa23a.",
  ".edc23cde.bbbbbb.ca32aaaaaa23ac.",
  ".edc23cde.bbbbbb.cca33322333acc.",
  ".edc23cde.bbbbbb.....a2332a.....",
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// When the light that starts in the heart of a leaf is at each of its
/// texels, row by row (`run_of_light`).
static ARRIVALS: LazyLock<Vec<Option<f32>>> = LazyLock::new(run_of_light);

/// The texels of the tile of a wing gate in the role `role`, as 0xAARRGGBB,
/// row by row (R632). A role after `GATE_METAL` is metal too.
pub(crate) fn gate_texels(role: usize) -> Vec<u32> {
  (0..TILE_SIDE * TILE_SIDE)
    .map(|i| {
      let (x, y) = ((i % TILE_SIDE) as usize, (i / TILE_SIDE) as usize);
      if role < GATE_GLOW {
        asleep(leaf_ink(role, x, y))
      } else if role < GATE_FRAME {
        glow(leaf_ink(role - GATE_GLOW, x, y))
      } else if role == GATE_FRAME {
        asleep(FRAME[y].as_bytes()[x])
      } else if role == GATE_FRAME_GLOW {
        glow(FRAME[y].as_bytes()[x])
      } else {
        asleep(metal_ink(x, y))
      }
    })
    .collect()
}

/// When the light that starts in the heart comes to each texel of a leaf,
/// `LEAF_WIDE` to a row from the top row down, as a part of its whole run
/// from 0 to 1, or None for a texel that never glows (R632).
pub(crate) fn gate_arrivals() -> &'static [Option<f32>] {
  &ARRIVALS
}

/// The letter at (`x`, `y`) of the tile `piece` of the six of a leaf.
fn leaf_ink(piece: usize, x: usize, y: usize) -> u8 {
  let (row, beside) = (piece / 2, piece % 2 == 1);
  let across = if beside {
    LEAF_INNER + x
  } else if x >= LEAF_INNER {
    x - LEAF_INNER
  } else {
    LEAF_INNER - 1 - x
  };
  LEAF[row * TILE_SIDE as usize + y].as_bytes()[across]
}

/// The letter of plain metal at (`x`, `y`): brushed upwards, so that it may
/// be drawn at any height.
fn metal_ink(x: usize, y: usize) -> u8 {
  let marks = b"bcbbcbabbcbbbabcbbab";
  marks[(x * 7 + y / 9 * 3) % marks.len()]
}

/// The colours of the letter `ink`: asleep, and awake where it glows.
///
/// # Panics
///
/// When `ink` is not in `INKS`.
fn colours(ink: u8) -> (u32, Option<u32>) {
  let row = INKS.iter().find(|row| row.0 == ink);
  let (_, dull, awake) = row.expect("a picture of a gate is in its inks");
  (*dull, *awake)
}

/// The texel of the letter `ink` in a gate that sleeps.
fn asleep(ink: u8) -> u32 {
  opaque(colours(ink).0)
}

/// The texel of the letter `ink` in the glow of an awake gate, which is
/// clear where nothing glows.
fn glow(ink: u8) -> u32 {
  colours(ink).1.map_or(0, opaque)
}

/// `rgb` as a texel that nothing shows through.
fn opaque(rgb: u32) -> u32 {
  0xFF00_0000 | rgb
}

/// How hard it is for the light to go into a texel of the letter `ink`: it
/// runs along the gold, more slowly up the quills, and what is glazed fills
/// up behind it. Metal lets it over to a line that hangs on no other.
fn drag(ink: u8) -> u32 {
  match ink {
    b'1'..=b'4' | b'w'..=b'z' => 1,
    b'm' | b'n' => 2,
    b'p'..=b't' => 5,
    _ => 7,
  }
}

/// The run of the light over a leaf: the shortest way from the heart to
/// each texel, by `drag`, as a part of the longest of them.
fn run_of_light() -> Vec<Option<f32>> {
  let (wide, high) = (LEAF_WIDE as i32, LEAF_HIGH as i32);
  let place = |x: i32, y: i32| (y * wide + x) as usize;
  let inks: Vec<u8> = LEAF.iter().flat_map(|row| row.bytes()).collect();
  let mut ways = vec![u32::MAX; inks.len()];
  ways[place(HEART.0, HEART.1)] = 0;
  let mut open = BinaryHeap::from([Reverse((0_u32, HEART.0, HEART.1))]);
  while let Some(Reverse((way, x, y))) = open.pop() {
    if way > ways[place(x, y)] {
      continue;
    }
    for (dx, dy) in (0..9).map(|i| (i % 3 - 1, i / 3 - 1)) {
      let (to_x, to_y) = (x + dx, y + dy);
      if !(0..wide).contains(&to_x) || !(0..high).contains(&to_y) {
        continue;
      }
      let to = place(to_x, to_y);
      let slants = dx != 0 && dy != 0;
      let step = if slants { STEPS.1 } else { STEPS.0 };
      let next = way + drag(inks[to]) * step;
      if next < ways[to] {
        ways[to] = next;
        open.push(Reverse((next, to_x, to_y)));
      }
    }
  }
  let glows = |i: usize| colours(inks[i]).1.is_some();
  let last = (0..ways.len()).filter(|&i| glows(i)).map(|i| ways[i]).max();
  let last = last.expect("something glows in a gate") as f32;
  let part = |i: usize| glows(i).then(|| ways[i] as f32 / last);
  (0..ways.len()).map(part).collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The side of a tile.
  const SIDE: usize = TILE_SIDE as usize;

  /// The picture of a whole gate asleep, or of what glows in it, 96 texels
  /// to a row, put together from the tiles as the gate shows them.
  fn whole(first: usize) -> Vec<Vec<u32>> {
    let tiles: Vec<Vec<u32>> =
      (0..6).map(|piece| gate_texels(first + piece)).collect();
    (0..LEAF_HIGH)
      .map(|y| {
        let row = |tile: usize| {
          let start = y % SIDE * SIDE;
          tiles[y / SIDE * 2 + tile][start..start + SIDE].to_vec()
        };
        let beside = row(1);
        let mirrored = beside.iter().rev().copied();
        mirrored.chain(row(0)).chain(beside.iter().copied()).collect()
      })
      .collect()
  }

  #[test]
  fn r632_every_letter_of_the_pictures_has_its_ink() {
    for row in LEAF {
      assert_eq!(row.len(), LEAF_WIDE, "{row}");
      assert!(row.bytes().all(|ink| colours(ink).0 > 0), "{row}");
    }
    for row in FRAME {
      assert_eq!(row.len(), SIDE, "{row}");
      assert!(row.bytes().all(|ink| colours(ink).0 > 0), "{row}");
    }
    let letters: std::collections::BTreeSet<u8> =
      INKS.iter().map(|row| row.0).collect();
    assert_eq!(letters.len(), INKS.len(), "each letter once");
  }

  #[test]
  fn r632_the_nine_cells_make_one_picture_that_is_its_own_mirror() {
    for first in [0, GATE_GLOW] {
      let picture = whole(first);
      assert_eq!(picture.len(), 96);
      for (y, row) in picture.iter().enumerate() {
        assert_eq!(row.len(), 96);
        let back: Vec<u32> = row.iter().rev().copied().collect();
        assert_eq!(*row, back, "row {y}");
      }
      // The heart lies on the seam: the four texels round its middle are of
      // its brightest ink.
      let heart = [(43, 47), (43, 48), (44, 47), (44, 48)];
      let ink = if first == 0 { asleep(b'w') } else { glow(b'w') };
      assert!(heart.iter().all(|&(y, x)| picture[y][x] == ink));
    }
  }

  #[test]
  fn r632_the_lines_go_on_from_cell_to_cell() {
    // Where a line crosses from one tile to the next, it has a neighbour
    // there: no more than a few texels of gold end at an edge of a cell.
    let picture = whole(GATE_GLOW);
    let gold = |x: usize, y: usize| {
      [b'3', b'4'].map(glow).contains(&picture[y][x])
    };
    let mut ends = 0;
    let mut crossings = 0;
    for x in 1..95 {
      for (y, beyond) in [(31, 32), (32, 31), (63, 64), (64, 63)] {
        if gold(x, y) {
          crossings += 1;
          let met = (x - 1..=x + 1).any(|x| picture[beyond][x] != 0);
          ends += usize::from(!met);
        }
      }
    }
    assert!(crossings > 60, "{crossings} lines cross");
    assert!(ends * 10 < crossings, "{ends} of {crossings} end there");
  }

  #[test]
  fn r632_what_glows_is_bright_and_the_metal_is_clear() {
    let sum = |texel: u32| {
      [16, 8, 0].iter().map(|by| (texel >> by) & 0xFF).sum::<u32>()
    };
    for (dull, bright) in [(0, GATE_GLOW), (GATE_FRAME, GATE_FRAME_GLOW)] {
      let (dull, bright) = (gate_texels(dull), gate_texels(bright));
      let mut lit = 0;
      for (asleep, awake) in dull.iter().zip(&bright) {
        assert_eq!(asleep >> 24, 0xFF, "the metal has no hole");
        if *awake != 0 {
          lit += 1;
          assert!(sum(*awake) > sum(*asleep), "{asleep:x} {awake:x}");
        }
      }
      assert!(lit > 100, "{lit} texels glow");
      assert!(lit < bright.len(), "and not all of them");
    }
    let metal = gate_texels(GATE_METAL);
    assert!(metal.iter().all(|texel| sum(*texel) < 0x90), "dark");
    assert_eq!(gate_texels(GATE_METAL + 1), metal);
  }

  #[test]
  fn r632_the_light_runs_from_the_heart_to_the_tips() {
    let run = gate_arrivals();
    assert_eq!(run.len(), LEAF_WIDE * LEAF_HIGH);
    let at = |x: usize, y: usize| run[y * LEAF_WIDE + x];
    assert_eq!(at(0, 44), Some(0.0), "it starts in the heart");
    let inks: Vec<u8> = LEAF.iter().flat_map(|row| row.bytes()).collect();
    for (ink, part) in inks.iter().zip(run) {
      assert_eq!(part.is_some(), colours(*ink).1.is_some());
      assert!(part.is_none_or(|part| (0.0..=1.0).contains(&part)));
    }
    let last = run.iter().flatten().fold(0.0_f32, |a, b| a.max(*b));
    assert_eq!(last, 1.0, "it is there at the end");
    // The bone over the heart is lit long before the tip of the wing.
    let first_of = |xs: std::ops::Range<usize>, ys: std::ops::Range<usize>| {
      ys.flat_map(|y| xs.clone().map(move |x| (x, y)))
        .filter_map(|(x, y)| at(x, y))
        .fold(f32::INFINITY, f32::min)
    };
    let bone = first_of(6..12, 24..30);
    let tip = first_of(43..46, 2..6);
    let foot = first_of(12..18, 86..92);
    assert!(bone < 0.4, "{bone}");
    assert!(tip > 0.7 && foot > 0.6, "{tip}, {foot}");
  }
}
