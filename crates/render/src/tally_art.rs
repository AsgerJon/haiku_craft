//! TallyArt: the pictures of the five gates before the challenge rooms (own
//! art, docs/challenge_gates_design.md, 4; R696).
//!
//! The art is in `crates/render/art/tally`, a file for each gate, and is
//! read as it is: this is the place to change a gate. The head of each file
//! tells its form, in short:
//!
//! - `INKS n`, then a line for each letter: the letter, its colour in the
//!   light of the place, then the colours in which it shines at rest, awake
//!   and while a fight runs, or `-` where it does not, and its name.
//! - `PART name x y wide high front back group`, then `arena` for a part on
//!   the side of the arena only and `flat` for one without edges, then its
//!   rows. A `.` is a hole. A name with a number is another picture of the
//!   part without one.
//!
//! Whoever adds a colour or a tile to the art has to change `TALLY_TILES`
//! (`tally_tiles.rs`), and the tests below hold the files to their checksums
//! so that no editor changes them unseen.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::str::FromStr;
use std::sync::LazyLock;

use haiku_core::{tally_of, TALLY_LEVELS};

use crate::tally_group::TallyGroup;
use crate::tally_ink::TallyInk;
use crate::tally_part::TallyPart;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The name and the text of the file of each gate, from 1 to 5.
const FILES: [(&str, &str); TALLY_LEVELS] = [
  ("gate_1.txt", include_str!("../art/tally/gate_1.txt")),
  ("gate_2.txt", include_str!("../art/tally/gate_2.txt")),
  ("gate_3.txt", include_str!("../art/tally/gate_3.txt")),
  ("gate_4.txt", include_str!("../art/tally/gate_4.txt")),
  ("gate_5.txt", include_str!("../art/tally/gate_5.txt")),
];

/// The word before the number of the inks.
const INKS: &str = "INKS ";

/// The letter of a hole.
const HOLE: u8 = b'.';

/// The art of each gate, once it is read.
static ARTS: LazyLock<[TallyArt; TALLY_LEVELS]> =
  LazyLock::new(|| FILES.map(|(file, text)| TallyArt::read(file, text)));

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The art of one gate.
#[derive(Debug)]
pub(crate) struct TallyArt {
  /// Its letters and their colours.
  pub(crate) inks: Vec<TallyInk>,
  /// Its parts, from the back to the front.
  pub(crate) parts: Vec<TallyPart>,
}

/// A line of a file: the name of the file and the number of the line, from
/// 0.
type Place<'a> = (&'a str, usize);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The art of gate `level`, read once.
///
/// # Panics
///
/// When there is no such gate, or when a file is not what its head says,
/// with its line.
pub(crate) fn tally_art(level: u8) -> &'static TallyArt {
  tally_of(ARTS.each_ref(), level)
}

impl TallyArt {
  /// Reads the art in `text`, the text of `file`.
  ///
  /// # Panics
  ///
  /// When it is not what its head says.
  fn read(file: &str, text: &'static str) -> TallyArt {
    let lines: Vec<&'static str> = text.lines().collect();
    let Some(head) = lines.iter().position(|line| line.starts_with(INKS))
    else {
      fault((file, 0), "there is no line with INKS");
    };
    let count: usize = number((file, head), &lines[head][INKS.len()..]);
    let first = head + 1;
    let mut next = first + count;
    if next > lines.len() {
      fault((file, head), "there are fewer inks than that");
    }
    let mut inks: Vec<TallyInk> = Vec::with_capacity(count);
    for (at, &line) in lines[first..next].iter().enumerate() {
      let place = (file, first + at);
      let ink = read_ink(place, line);
      if inks.iter().any(|other| other.letter == ink.letter) {
        fault(place, "the letter has an ink already");
      }
      inks.push(ink);
    }
    let mut parts = Vec::new();
    while next < lines.len() {
      let part = read_part(file, &lines, next, &inks);
      next += 1 + part.high;
      parts.push(part);
    }
    TallyArt { inks, parts }
  }
}

/// Stops over a line of a file.
fn fault(place: Place<'_>, what: &str) -> ! {
  let (file, line) = place;
  panic!("{file}, line {}: {what}", line + 1)
}

/// The number that `word` is.
///
/// # Panics
///
/// When it is none, with its line.
fn number<T: FromStr>(place: Place<'_>, word: &str) -> T {
  match word.trim().parse() {
    Ok(number) => number,
    Err(_) => fault(place, &format!("`{word}` is no such number")),
  }
}

/// The colour that `word` is, as 0xRRGGBB.
///
/// # Panics
///
/// When it is not six digits, with its line.
fn colour(place: Place<'_>, word: &str) -> u32 {
  match u32::from_str_radix(word, 16) {
    Ok(rgb) if word.len() == 6 => rgb,
    _ => fault(place, &format!("`{word}` is no colour")),
  }
}

/// The ink that the line `line` tells of.
///
/// # Panics
///
/// When the line tells of none.
fn read_ink(place: Place<'_>, line: &'static str) -> TallyInk {
  let words: Vec<&'static str> = line.split_whitespace().collect();
  let &[letter, dull, rest, calm, wave, stuff] = words.as_slice() else {
    fault(place, "an ink has a letter, four colours and a name");
  };
  let &[letter] = letter.as_bytes() else {
    fault(place, "the letter of an ink is one byte");
  };
  if letter == HOLE {
    fault(place, "a point is a hole and no ink");
  }
  TallyInk {
    letter,
    dull: colour(place, dull),
    shine: [rest, calm, wave]
      .map(|word| (word != "-").then(|| colour(place, word))),
    stuff,
  }
}

/// The part whose head is line `head` of `lines`, with its letters turned
/// into the numbers of `inks`.
///
/// # Panics
///
/// When it is not what its head says.
fn read_part(
  file: &str,
  lines: &[&'static str],
  head: usize,
  inks: &[TallyInk],
) -> TallyPart {
  let place = (file, head);
  let words: Vec<&'static str> = lines[head].split_whitespace().collect();
  let (measures, flags) = match words.as_slice() {
    ["PART", rest @ ..] if rest.len() >= 8 => rest.split_at(8),
    _ => fault(place, "a part has a name, seven measures and a group"),
  };
  let named = measures[0];
  let name = named.trim_end_matches(|c: char| c.is_ascii_digit());
  let picture = if name.len() == named.len() {
    0
  } else {
    number(place, &named[name.len()..])
  };
  let Some(group) = TallyGroup::named(measures[7]) else {
    fault(place, "there is no such group");
  };
  let front: f32 = number(place, measures[5]);
  let mut flat = false;
  for &flag in flags {
    match flag {
      "flat" => flat = true,
      "arena" if front < 0.0 => {}
      _ => fault(place, "a part is `flat`, or it is behind the `arena`"),
    }
  }
  let wide: usize = number(place, measures[3]);
  let high: usize = number(place, measures[4]);
  let first = head + 1;
  let Some(rows) = lines.get(first..first + high) else {
    fault(place, "the part has fewer rows than that");
  };
  let mut texels = Vec::with_capacity(wide * high);
  for (at, row) in rows.iter().enumerate() {
    let place = (file, first + at);
    if row.len() != wide {
      fault(place, &format!("the row is not {wide} letters wide"));
    }
    for letter in row.bytes() {
      if letter == HOLE {
        texels.push(0);
        continue;
      }
      let ink = inks.iter().position(|ink| ink.letter == letter);
      let Some(ink) = ink.and_then(|ink| u8::try_from(ink + 1).ok()) else {
        fault(place, "a letter has no ink");
      };
      texels.push(ink);
    }
  }
  TallyPart {
    name,
    picture,
    x: number(place, measures[1]),
    y: number(place, measures[2]),
    wide,
    high,
    front,
    back: number(place, measures[6]),
    group,
    flat,
    texels,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_core::Rgb;

  use crate::light_map::LightMap;
  use crate::tally_look::TallyLook;
  use crate::tally_marks::tally_strokes;

  /// The rows in which the marks are (design, 3).
  const BAND: std::ops::Range<i32> = 38..90;

  /// The place in the opening and the ink of each texel of `part`.
  fn texels_of<'a>(
    art: &'a TallyArt,
    part: &'a TallyPart,
  ) -> impl Iterator<Item = (i32, i32, &'a TallyInk)> + 'a {
    let size = (part.wide as i32, part.high as i32);
    (0..size.0 * size.1).filter_map(move |at| {
      let (column, row) = (at % size.0, at / size.0);
      let ink = part.ink(column, row)?;
      Some((part.x + column, part.y + row, &art.inks[ink]))
    })
  }

  /// The three channels of `rgb`, from red to blue.
  fn channels(rgb: u32) -> [u8; 3] {
    let rgb = Rgb::from_hex(rgb);
    [rgb.r, rgb.g, rgb.b]
  }

  #[test]
  fn r696_the_files_of_the_art_are_those_that_the_owner_saw() {
    // Their lengths are those of section 4 of the design. Its checksums are
    // SHA-256, which this project has not got, so these are FNV-1a over the
    // very files whose SHA-256 was right.
    let want = [
      (45_180, 0x4988_49DE_1EF8_9CEF),
      (41_037, 0x36A1_916B_FCA2_6D61),
      (42_086, 0xF7E2_5221_2369_AB11),
      (46_396, 0x819D_6ED4_748C_75E7),
      (88_253, 0x7970_6F4D_7BC2_2D72),
    ];
    for ((file, text), want) in FILES.into_iter().zip(want) {
      let hash = text.bytes().fold(0xCBF2_9CE4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3)
      });
      assert_eq!((text.len(), hash), want, "{file}");
    }
  }

  #[test]
  fn r696_every_part_of_the_five_gates_is_read() {
    let counts = [1, 2, 3, 4, 5].map(|level| {
      let art = tally_art(level);
      (art.inks.len(), art.parts.len())
    });
    assert_eq!(counts, [(56, 5), (37, 6), (39, 10), (40, 21), (50, 16)]);
    let last = &tally_art(5).parts[15];
    assert_eq!((last.name, last.picture), ("fire", 3));
    assert_eq!((last.x, last.y, last.wide, last.high), (0, 96, 96, 32));
    assert!(last.flat && last.group == TallyGroup::Low);
    for level in 1..=5 {
      let art = tally_art(level);
      for part in &art.parts {
        assert!(part.front > part.back, "{level}: {}", part.name);
        assert!(texels_of(art, part).next().is_some(), "{}", part.name);
      }
      for ink in &art.inks {
        // Asleep only what shines awake too, and red the same as awake: the
        // picture on its way from one look to the next counts on it.
        let [rest, calm, wave] = ink.shine;
        assert!(rest.is_none() || calm.is_some(), "{level}: {ink:?}");
        assert_eq!(calm.is_some(), wave.is_some(), "{level}: {ink:?}");
      }
    }
  }

  #[test]
  fn r696_the_marks_shine_where_they_stand_and_nowhere_else() {
    for level in 1..=5 {
      let art = tally_art(level);
      // The chalk is the work of a hand.
      let half = if level == 1 { 5.5 } else { 3.5 };
      let strokes = tally_strokes(level);
      let mut met = vec![0; strokes.len()];
      let mut cut = 0;
      for part in &art.parts {
        for (x, y, ink) in texels_of(art, part) {
          if !BAND.contains(&y) || !ink.is_mark() {
            continue;
          }
          assert!(ink.shine.iter().all(Option::is_some), "{ink:?}");
          let middle = f64::from(x) + 0.5;
          if ink.stuff == "cut" {
            let off = middle + f64::from(y) + 0.5 - 112.0;
            assert!(off.abs() <= 8.0, "{level}: the cut at {x}, {y}");
            cut += 1;
            continue;
          }
          let at = strokes
            .iter()
            .position(|stroke| (middle - stroke).abs() <= half);
          let at = at.expect("a mark stands at its stroke");
          met[at] += 1;
        }
      }
      assert!(met.iter().all(|&texels| texels > 250), "{level}: {met:?}");
      assert_eq!(cut > 0, level == 5, "gate {level}");
    }
  }

  #[test]
  fn r696_white_is_for_the_cut_alone() {
    let most = channels(0xFF_E8_90);
    for ink in &tally_art(5).inks {
      if !["mark", "fire"].contains(&ink.stuff) {
        continue;
      }
      let calm = ink.shine[TallyLook::Calm.index()];
      let calm = channels(calm.expect("it shines awake"));
      let within = calm.iter().zip(most).all(|(&is, most)| is <= most);
      assert!(within, "{ink:?}");
    }
    let mut cut = tally_art(5).inks.iter().filter(|ink| ink.stuff == "cut");
    let calm = TallyLook::Calm.index();
    assert!(cut.any(|ink| ink.shine[calm] == Some(0xFF_FF_FF)));
  }

  #[test]
  fn r696_a_stroke_asleep_outshines_what_lies_beside_it() {
    // At block light 9, in the light that leaves the screen (design, 3).
    let light = LightMap::build(1.0, Rgb::from_hex(0xFF_FF_FF), 0.5);
    let light = channels(light.sample(9.0, 0.0).to_u32());
    let shine = |rgb: [f64; 3]| {
      let [red, green, blue] = rgb.map(|part| (part / 255.0).powf(2.2));
      0.2126 * red + 0.7152 * green + 0.0722 * blue
    };
    for level in 1..=5 {
      let art = tally_art(level);
      // The leaves alone, from the back to the front: what covers a texel is
      // what one sees of it.
      let mut seen = vec![None; 96 * 128];
      let moving = art.parts.iter().filter(|part| {
        let still = [TallyGroup::Still, TallyGroup::Pupil, TallyGroup::Bar];
        part.picture == 0 && !still.contains(&part.group)
      });
      for part in moving {
        for (x, y, ink) in texels_of(art, part) {
          if (0..96).contains(&x) && (0..128).contains(&y) {
            seen[(y * 96 + x) as usize] = Some(ink);
          }
        }
      }
      let (mut mark, mut beside) = ((0.0, 0), (0.0, 0));
      for (at, ink) in seen.iter().enumerate() {
        let (x, y) = ((at % 96) as f64 + 0.5, at / 96);
        let near = tally_strokes(level).iter().any(|s| (x - s).abs() < 11.0);
        let (true, true, Some(ink)) = (near, (40..88).contains(&y), ink)
        else {
          continue;
        };
        let (sum, bright) = match ink.shine[TallyLook::Rest.index()] {
          Some(rgb) => (&mut mark, channels(rgb).map(f64::from)),
          None => {
            let dull = channels(ink.dull);
            let lit = [0, 1, 2]
              .map(|k| f64::from(dull[k]) * f64::from(light[k]) / 255.0);
            (&mut beside, lit)
          }
        };
        sum.0 += shine(bright);
        sum.1 += 1;
      }
      let mean = |(sum, count): (f64, i32)| sum / f64::from(count);
      let times = mean(mark) / mean(beside);
      assert!(times >= 5.0, "gate {level}: {times}");
    }
  }

  #[test]
  fn r696_no_dark_line_runs_beside_the_cut() {
    let art = tally_art(5);
    let calm = TallyLook::Calm.index();
    let mut met = 0;
    for part in &art.parts {
      if !["slab", "slash"].contains(&part.name) {
        continue;
      }
      for (x, y, ink) in texels_of(art, part) {
        if (x + y + 1 - 112).abs() > 2 {
          continue;
        }
        let shown = ink.shine[calm].expect("beside the cut all shines");
        let brightest = channels(shown).into_iter().max();
        assert!(brightest >= Some(0x90), "{}: {x}, {y}", part.name);
        met += 1;
      }
    }
    assert!(met > 400, "{met} texels beside the cut");
  }

  #[test]
  #[should_panic(expected = "test.txt, line 4: a letter has no ink")]
  fn r696_a_fault_in_the_art_is_told_with_its_line() {
    let text = "INKS 1\na 102030 - - - old\nPART x 0 0 2 1 1 -1 still\nab";
    let lines: Vec<&'static str> = text.lines().collect();
    assert_eq!(lines.len(), 4);
    TallyArt::read("test.txt", text);
  }
}
