//! ShipDecks: the five floor plans of the great End ship, one sign a column
//! (docs/end_ship_design.md, 12.1, 12.2 and 19, "the five plans"; R600).
//!
//! A port of the program of the design, line by line. It keeps the order of
//! the program, since a later sign overwrites an earlier one, and the names
//! of its functions, but for `box`, which is a word of the language and is
//! `fill` here, and `box(.., True)`, which is `both`. The whole plan is our
//! own (APPROX, R600). The signs are explained in section 12.1 of the
//! design, and `ShipCells` turns them into blocks.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ship_form::{h1, h2, h4, hs, hw, inside, rim, top5};
use crate::ship_form::{Half, LEN, MID, ROWS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of decks: 1 is the hold and 5 the bridge.
const DECKS: i32 = 5;

/// The islands of the map in the floor of the chart hall, each as its
/// middle and its radius: `ISLES` of the program.
const ISLES: [(i32, i32, i32); 5] = [
  (109, 20, 1),
  (113, 12, 1),
  (118, 19, 2),
  (123, 12, 2),
  (127, 20, 1),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The five plans, `P` of the program: a sign for each deck, row and
/// column, a blank where a deck has nothing.
pub(crate) struct ShipDecks {
  /// The signs, by deck, then by row, then by column.
  signs: Vec<char>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The lane of the map, from the first island to the golden point, in the
/// order in which it lights: `LANE` of the program, as columns of deck 3.
pub(crate) fn lane() -> Vec<(i32, i32)> {
  let mut out: Vec<(i32, i32)> = (15..=18).rev().map(|z| (108, z)).collect();
  out.extend((109..122).map(|x| (x, 15)));
  out.push((121, 16));
  out.extend((122..129).map(|x| (x, 16)));
  out
}

/// The place of column (`x`, `z`) of deck `d` in the signs.
///
/// # Panics
///
/// When the column lies beside the plan, or there is no such deck.
fn index(d: i32, x: i32, z: i32) -> usize {
  assert!(
    (1..=DECKS).contains(&d)
      && (0..LEN).contains(&x)
      && (0..ROWS).contains(&z),
    "column ({x}, {z}) of deck {d} is outside the plan"
  );
  (((d - 1) * ROWS + z) * LEN + x) as usize
}

impl ShipDecks {
  /// The five plans of the ship.
  pub(crate) fn drawn() -> ShipDecks {
    let mut decks = ShipDecks {
      signs: vec![' '; (DECKS * ROWS * LEN) as usize],
    };
    decks.hold();
    decks.lived_in_aft();
    decks.berths();
    decks.mess_and_heart();
    decks.garden_and_bow();
    decks.runner();
    decks.open_deck();
    decks.chart_hall();
    decks.upper_deck();
    decks.bridge();
    decks
  }

  /// The sign of column (`x`, `z`) of deck `d`.
  pub(crate) fn sign(&self, d: i32, x: i32, z: i32) -> char {
    self.signs[index(d, x, z)]
  }

  /// `put` of the program: one sign.
  fn put(&mut self, d: i32, x: i32, z: i32, c: char) {
    self.signs[index(d, x, z)] = c;
  }

  /// `box` of the program: a rectangle of signs, both ends included.
  fn fill(&mut self, d: i32, x0: i32, x1: i32, z0: i32, z1: i32, c: char) {
    for x in x0..=x1 {
      for z in z0..=z1 {
        self.put(d, x, z, c);
      }
    }
  }

  /// `box(.., True)` of the program: a rectangle and its mirror image on
  /// the other side of the middle row.
  fn both(&mut self, d: i32, x0: i32, x1: i32, z0: i32, z1: i32, c: char) {
    for x in x0..=x1 {
      for z in z0..=z1 {
        self.put(d, x, z, c);
        self.put(d, x, 32 - z, c);
      }
    }
  }

  /// `two` of the program: one sign and its mirror image.
  fn two(&mut self, d: i32, x: i32, z: i32, c: char) {
    self.put(d, x, z, c);
    self.put(d, x, 32 - z, c);
  }

  /// `room` of the program: the form `h` from `x0` to `x1`, with `wall`
  /// on its rim and bare floor inside.
  fn room(&mut self, d: i32, h: Half, x0: i32, x1: i32, wall: char) {
    for x in x0..=x1 {
      for z in 0..ROWS {
        if inside(h, x, z) {
          self.put(d, x, z, if rim(h, x, z) { wall } else { '.' });
        }
      }
    }
  }

  /// `across` of the program: a wall across the form `h` at column `x`.
  fn across(&mut self, d: i32, h: Half, x: i32) {
    for z in 0..ROWS {
      if inside(h, x, z) {
        self.put(d, x, z, '#');
      }
    }
  }

  /// `side` of the program: `c` in both hull walls at the columns `xs`.
  fn side(
    &mut self,
    d: i32,
    h: Half,
    xs: impl IntoIterator<Item = i32>,
    c: char,
  ) {
    for x in xs {
      self.two(d, x, MID - h(x), c);
    }
  }

  /// `flight` of the program: a flight of six steps, with the columns `xs`
  /// from step 1 to step 6 over the rows `z0` to `z1`, the opening over it,
  /// and side walls where a fall would hurt. Five free cells lie before
  /// its foot and behind its head in every row, and one can walk past both
  /// (R613, R630); a way along the rail round its opening is two cells wide
  /// or more, or there is none. `ship_proof` holds the rule.
  fn flight(
    &mut self,
    d: i32,
    xs: impl IntoIterator<Item = i32>,
    z0: i32,
    z1: i32,
  ) {
    for (x, n) in xs.into_iter().zip('1'..='6') {
      if n >= '3' {
        for z in [z0 - 1, z1 + 1] {
          if matches!(self.sign(d, x, z), '.' | 'r') {
            self.put(d, x, z, '#');
          }
        }
      }
      self.fill(d, x, x, z0, z1, n);
      self.fill(d + 1, x, x, z0, z1, if n == '6' { 'S' } else { 'o' });
    }
  }

  /// `flight(.., True)` of the program: a flight and its mirror image. As
  /// there, the port side alone decides where a side wall stands.
  fn flights(
    &mut self,
    d: i32,
    xs: impl IntoIterator<Item = i32>,
    z0: i32,
    z1: i32,
  ) {
    for (x, n) in xs.into_iter().zip('1'..='6') {
      if n >= '3' {
        for z in [z0 - 1, z1 + 1] {
          if matches!(self.sign(d, x, z), '.' | 'r') {
            self.two(d, x, z, '#');
          }
        }
      }
      self.both(d, x, x, z0, z1, n);
      self.both(d + 1, x, x, z0, z1, if n == '6' { 'S' } else { 'o' });
    }
  }

  /// `run` of the program: the carpet over a rectangle, on bare floor only.
  fn run(&mut self, d: i32, x0: i32, x1: i32, z0: i32, z1: i32) {
    for x in x0..=x1 {
      for z in z0..=z1 {
        if self.sign(d, x, z) == '.' {
          self.put(d, x, z, '~');
        }
      }
    }
  }

  /// Deck 1: the hold and the foot of the Heart.
  fn hold(&mut self) {
    self.room(1, h1, 39, 124, '#');
    self.across(1, h1, 39);
    self.across(1, h1, 100);
    self.across(1, h1, 124);
    self.fill(1, 100, 100, 15, 17, 'D');
    for x in (50..98).step_by(6) {
      self.fill(1, x, x + 2, 6, 9, 'q');
      self.put(1, x + 1, 11, 'q');
      // not where the stair to the stores ends
      if x > 50 {
        self.fill(1, x, x + 2, 23, 26, 'q');
        self.put(1, x + 1, 21, 'q');
      }
    }
    // but behind it
    self.fill(1, 40, 42, 25, 28, 'q');
    self.put(1, 43, 28, 'q');
    for (x, z) in [(57, 8), (81, 8), (69, 24), (93, 24)] {
      self.put(1, x, z, 'p');
    }
    self.put(1, 63, 5, 'b');
    self.put(1, 87, 27, 'b');
    self.put(1, 98, 16, '*');
    self.put(1, 60, 12, '*');
    self.put(1, 78, 20, '*');
    self.side(1, h1, (47..122).step_by(9), 'l');
    self.fill(1, 108, 116, 12, 20, 'a');
    self.two(1, 121, 8, 'p');
    self.two(1, 122, 15, '*');
    self.put(1, 48, 24, '*');
  }

  /// Deck 2, where they lived, from the sail locker to the stair hall.
  fn lived_in_aft(&mut self) {
    self.room(2, h2, 6, 150, '#');
    for x in [6, 23, 39, 51, 64, 71, 78, 85, 100, 124, 144] {
      self.across(2, h2, x);
    }
    for x in [23, 39, 51] {
      self.put(2, x, 16, 'd');
    }
    // sail locker
    for x in (9..21).step_by(3) {
      self.both(2, x, x + 1, 6, 8, 'w');
    }
    self.put(2, 8, 16, 'c');
    self.two(2, 9, 13, 'p');
    self.put(2, 8, 11, '*');
    // galley
    self.fill(2, 26, 36, 3, 3, 'B');
    self.fill(2, 27, 35, 29, 29, 'v');
    self.fill(2, 28, 34, 10, 10, 'T');
    self.put(2, 31, 10, 't');
    self.fill(2, 28, 34, 22, 22, 'T');
    self.put(2, 30, 22, 't');
    self.put(2, 25, 28, 'b');
    self.put(2, 37, 28, 'b');
    self.put(2, 37, 4, 'p');
    // stores
    for x in [41, 45, 49] {
      self.fill(2, x, x + 1, 5, 7, 'q');
    }
    self.put(2, 47, 12, 'b');
    self.put(2, 46, 21, '*');
    self.put(2, 41, 11, 'p');
    self.put(2, 41, 21, 'p');
    self.flight(1, (45..51).rev(), 26, 28);
    self.fill(2, 45, 50, 25, 25, 'r');
    self.fill(2, 45, 50, 29, 29, 'r');
    // no blind alley between the rail and the hull (R630)
    self.fill(2, 45, 50, 30, 30, 'q');
    // stair hall and the hatch
    self.fill(2, 64, 64, 13, 19, 'O');
    self.two(2, 55, 2, '*');
    self.two(2, 57, 11, '*');
    self.two(2, 53, 4, 'p');
    self.both(2, 57, 59, 3, 3, 'q');
  }

  /// Deck 2: the six cabins and the hall between them.
  fn berths(&mut self) {
    self.both(2, 65, 84, 12, 12, '#');
    self.fill(2, 65, 84, 13, 19, '.');
    self.fill(2, 71, 71, 13, 19, '.');
    self.fill(2, 78, 78, 13, 19, '.');
    self.fill(2, 85, 85, 13, 19, 'O');
    for x in [67, 74, 81] {
      self.two(2, x, 12, 'D');
    }
    self.put(2, 81, 20, 'd');
    for x in [65, 72, 79] {
      self.two(2, x + 1, 3, 'U');
      self.two(2, x + 1, 4, 'u');
      self.two(2, x + 4, 3, 'U');
      self.two(2, x + 4, 4, 'u');
      self.two(2, x + 5, 9, 'T');
      self.two(2, x, 9, 'B');
    }
    // the two sisters
    self.put(2, 70, 9, 't');
    self.put(2, 65, 6, 'p');
    // the wing maker
    self.put(2, 77, 9, 'p');
    self.fill(2, 73, 75, 7, 8, 'w');
    // the letter writer
    self.put(2, 84, 9, 'c');
    self.put(2, 84, 7, 'h');
    // the child
    self.fill(2, 66, 69, 24, 24, 'Z');
    self.put(2, 70, 26, 'p');
    // the cook
    self.put(2, 77, 23, 'c');
    self.put(2, 72, 26, 'B');
    // the empty room
    self.fill(2, 79, 84, 27, 29, '.');
    self.put(2, 82, 28, 't');
    self.put(2, 82, 27, 'h');
    self.put(2, 84, 23, '.');
    self.put(2, 79, 23, '.');
    for x in [66, 70, 73, 77, 80, 84] {
      self.two(2, x, 13, '*');
    }
  }

  /// Deck 2: the mess and the gallery round the well of the Heart.
  fn mess_and_heart(&mut self) {
    self.both(2, 89, 96, 9, 10, 'T');
    for x in 89..97 {
      self.two(2, x, 8, 'h');
      self.two(2, x, 11, 'h');
    }
    self.put(2, 96, 11, '.');
    self.put(2, 97, 13, 'h');
    for x in [90, 93, 96] {
      self.put(2, x, 9, 't');
      self.put(2, x - 1, 22, 't');
    }
    self.two(2, 87, 4, 'B');
    self.two(2, 88, 4, 'B');
    self.two(2, 98, 4, 'p');
    self.fill(2, 100, 100, 15, 17, 'D');
    // the gallery of the Heart
    self.fill(2, 107, 117, 11, 21, 'o');
    self.both(2, 106, 118, 10, 10, 'r');
    self.fill(2, 106, 106, 10, 22, 'r');
    self.fill(2, 118, 118, 10, 22, 'r');
    self.flight(1, (106..112).rev(), 5, 6);
    self.put(1, 110, 4, '#');
    self.fill(2, 106, 111, 7, 7, 'r');
    self.fill(2, 106, 111, 4, 4, 'r');
    self.fill(2, 112, 112, 4, 7, 'r');
    // nor a gap where the hull steps in
    self.fill(2, 111, 112, 3, 3, '#');
    self.two(2, 101, 13, '*');
    self.two(2, 123, 13, '*');
    self.fill(2, 124, 124, 15, 17, 'D');
  }

  /// Deck 2: the garden, the stair in the bow, the little post before it,
  /// and the lamps and windows of the whole deck.
  fn garden_and_bow(&mut self) {
    // none before the stair
    let beds =
      [(126, 9), (126, 12), (129, 9), (129, 12), (132, 9), (135, 9)];
    for (x, z) in beds {
      let c = if (x + z) % 2 == 1 { 'C' } else { 'E' };
      self.two(2, x, z, c);
    }
    self.two(2, 129, 7, 'C');
    self.two(2, 126, 7, 'E');
    self.two(2, 134, 9, '*');
    self.two(2, 128, 14, '*');
    self.put(2, 131, 8, 'b');
    self.put(2, 131, 24, 'b');
    self.side(2, h2, 126..136, 'W');
    // the stair in the bow, which stands free, and the little post before it
    self.two(2, 139, 12, '*');
    self.both(2, 144, 144, 11, 12, 'D');
    self.put(2, 147, 16, 'h');
    self.put(2, 146, 14, 't');
    self.put(2, 145, 16, 'p');
    self.side(2, h2, [147, 148, 149], 'W');
    self.fill(2, 150, 150, 14, 18, 'W');
    for (x0, x1) in
      [(8, 21), (26, 37), (41, 50), (65, 84), (87, 98), (102, 122)]
    {
      self.side(2, h2, (x0 + 2..x1).step_by(5), 'W');
      self.side(2, h2, (x0 + 4..x1).step_by(5), 'l');
    }
  }

  /// Deck 2: the runner from the stair hall to the stair in the bow.
  fn runner(&mut self) {
    self.run(2, 60, 105, 15, 17);
    self.run(2, 105, 105, 9, 23);
    self.run(2, 105, 119, 9, 9);
    self.run(2, 105, 119, 23, 23);
    self.run(2, 119, 119, 9, 23);
    self.run(2, 119, 134, 15, 17);
  }

  /// Deck 3: the open deck and the master's cabin.
  fn open_deck(&mut self) {
    self.room(3, hw, 0, 160, 'R');
    self.room(3, hs, 0, 22, '#');
    // opens at the quay only
    self.put(3, 22, 16, 'X');
    for z in [12, 13, 19, 20] {
      self.put(3, 22, z, 'W');
    }
    for z in [10, 11, 12, 15, 16, 17, 20, 21, 22] {
      self.put(3, 0, z, 'W');
    }
    self.side(3, hs, [5, 6, 7, 13, 14, 15], 'W');
    self.fill(3, 2, 2, 14, 18, 'T');
    self.put(3, 2, 17, 't');
    self.put(3, 3, 16, 'h');
    self.fill(3, 6, 6, 7, 9, 'u');
    self.fill(3, 5, 5, 7, 9, 'U');
    self.put(3, 8, 7, 'e');
    self.both(3, 16, 20, 2, 2, 'B');
    self.put(3, 6, 25, 'c');
    self.put(3, 8, 25, 'p');
    self.fill(3, 10, 14, 14, 18, 'Z');
    self.flights(3, (23..29).rev(), 1, 3);
    self.both(3, 23, 28, 0, 0, '#');
    self.fill(3, 33, 39, 0, 0, '.');
    self.put(3, 32, 0, 'I');
    self.put(3, 40, 0, 'I');
    self.flight(2, (54..60).rev(), 13, 19);
    for x in 60..64 {
      self.fill(3, x, x, 13, 19, 'o');
    }
    self.both(3, 55, 64, 12, 12, 'r');
    self.fill(3, 64, 64, 12, 20, 'r');
    self.two(3, 54, 12, 'f');
    self.two(3, 40, 12, '*');
    self.two(3, 48, 12, '*');
    self.fill(3, 34, 38, 1, 14, ':');
    self.both(3, 34, 53, 14, 15, ':');
    self.fill(3, 45, 53, 16, 16, ':');
    self.fill(3, 34, 43, 16, 16, ':');
    for x in [44, 74, 92] {
      self.put(3, x, 16, 'M');
    }
    for (x, z) in [
      (47, 5),
      (48, 5),
      (47, 4),
      (94, 26),
      (95, 26),
      (95, 25),
      (36, 26),
      (37, 26),
      (37, 25),
    ] {
      self.put(3, x, z, 'q');
    }
    // ropes, coiled
    for (x, z) in
      [(42, 11), (76, 13), (90, 19), (96, 5), (97, 5), (26, 9), (26, 23)]
    {
      self.put(3, x, z, 'w');
    }
    // three boats on their chocks
    for (x0, z0) in [(71, 4), (71, 25), (43, 25)] {
      self.fill(3, x0 + 1, x0 + 7, z0, z0, 'J');
      self.fill(3, x0 + 1, x0 + 7, z0 + 3, z0 + 3, 'J');
      for x in [x0, x0 + 8] {
        self.fill(3, x, x, z0 + 1, z0 + 2, 'J');
      }
      for x in [x0 + 2, x0 + 5] {
        self.fill(3, x, x, z0 + 1, z0 + 2, 'T');
      }
    }
    // two cargo hatches
    self.fill(3, 80, 86, 14, 18, 'a');
    self.fill(3, 26, 30, 14, 18, 'a');
    for (x0, x1) in [(69, 76), (80, 87), (91, 97)] {
      self.both(3, x0, x1, 10, 10, 'r');
    }
  }

  /// Deck 3: the chart hall with the map in its floor, and the head of the
  /// stair in the bow.
  fn chart_hall(&mut self) {
    self.room(3, h4, 100, 146, '#');
    self.fill(3, 100, 100, 15, 17, 'H');
    self.fill(3, 146, 146, 15, 17, 'H');
    for z in [5, 6, 7, 10, 11] {
      self.two(3, 100, z, 'W');
    }
    self.two(3, 146, 13, 'W');
    self.fill(3, 107, 130, 10, 22, 'K');
    for (cx, cz, r) in ISLES {
      for x in cx - r..=cx + r {
        for z in cz - r..=cz + r {
          if (x - cx).abs() + (z - cz).abs() <= r {
            self.put(3, x, z, 'k');
          }
        }
      }
    }
    for (x, z) in lane() {
      self.put(3, x, z, 'n');
    }
    self.put(3, 129, 16, 'N');
    self.flights(3, (106..112).rev(), 2, 4);
    self.two(3, 110, 1, '#');
    for x in 117..131 {
      self.two(3, x, MID - hw(x) + 1, 'B');
    }
    self.two(3, 134, 7, 'T');
    self.two(3, 135, 7, 't');
    self.two(3, 134, 8, 'h');
    self.side(3, h4, [139, 140, 142, 143], 'W');
    self.side(3, h4, [102, 105, 113, 119, 125, 131, 137, 145], 'l');
    self.two(3, 109, 6, '*');
    self.two(3, 138, 12, '*');
    self.two(3, 145, 10, '*');
    self.two(3, 132, 9, '*');
    self.put(3, 104, 9, 'c');
    self.side(3, h4, [103, 104], 'W');
    self.flight(2, 135..141, 14, 18);
    self.both(3, 134, 140, 13, 13, 'r');
    self.fill(3, 134, 134, 13, 19, 'r');
    for z in [11, 21] {
      self.run(3, 133, 144, z, z);
    }
    self.run(3, 141, 145, 11, 21);
    self.run(3, 131, 132, 8, 24);
    for z in [8, 24] {
      self.run(3, 114, 131, z, z);
    }
    self.run(3, 113, 113, 3, 8);
    self.run(3, 113, 113, 24, 29);
    self.run(3, 112, 112, 3, 3);
    self.run(3, 112, 112, 29, 29);
  }

  /// Deck 4: the quarterdeck, the gallery and the sleepers' room.
  fn upper_deck(&mut self) {
    self.room(4, hs, 0, 22, 'R');
    self.fill(4, 22, 22, 4, 28, 'R');
    self.both(4, 22, 22, 1, 3, '.');
    self.two(4, 1, 9, '*');
    self.put(4, 1, 16, '*');
    self.fill(4, 6, 6, 13, 19, 'h');
    self.flights(3, (23..29).rev(), 1, 3);
    self.room(4, h4, 100, 146, '#');
    self.fill(4, 107, 125, 11, 21, 'o');
    self.both(4, 106, 126, 10, 10, 'r');
    self.fill(4, 106, 106, 10, 22, 'r');
    self.fill(4, 126, 126, 10, 22, 'r');
    self.flights(3, (106..112).rev(), 2, 4);
    self.both(4, 106, 112, 5, 5, 'r');
    self.both(4, 112, 112, 2, 5, 'r');
    self.both(4, 106, 110, 1, 1, 'r');
    self.across(4, h4, 129);
    self.put(4, 129, 16, 'd');
    for x in (131..146).step_by(2) {
      self.two(4, x, 11, 'U');
      self.two(4, x, 12, 'u');
      if hw(x) >= 10 {
        self.two(4, x, 7, 'U');
        self.two(4, x, 8, 'u');
      }
    }
    self.side(4, h4, [106, 112, 133, 137, 141], 'W');
    self.fill(4, 146, 146, 14, 18, 'W');
    self.side(4, h4, [103, 109, 121, 127, 131, 135, 139, 143], 'l');
    self.both(4, 101, 101, 5, 13, 'B');
    for x in 118..125 {
      for z in MID - hw(x) + 1..4 {
        self.two(4, x, z, '#');
      }
    }
    self.two(4, 106, 9, '*');
    self.two(4, 113, 9, '*');
    // the foot of the last stair
    self.two(4, 113, 2, '*');
    self.two(4, 145, 13, 't');
    self.put(4, 104, 16, 'T');
    self.put(4, 103, 16, 'h');
    self.two(4, 104, 17, 't');
    self.flights(4, 118..124, 4, 6);
    self.run(4, 103, 106, 3, 3);
    self.run(4, 103, 106, 29, 29);
    self.run(4, 103, 103, 3, 8);
    self.run(4, 103, 103, 24, 29);
    self.run(4, 103, 116, 7, 7);
    self.run(4, 103, 116, 25, 25);
    self.run(4, 116, 117, 5, 7);
    self.run(4, 116, 117, 25, 27);
  }

  /// Deck 5: the bridge and the wing room.
  fn bridge(&mut self) {
    for x in 100..147 {
      for z in 0..ROWS {
        if inside(h4, x, z) {
          self.put(5, x, z, 'Q');
        }
      }
    }
    self.room(5, top5, 124, 146, 'V');
    for x in 125..147 {
      for z in 0..ROWS {
        let post = matches!(x, 129 | 135 | 141)
          || (x == 146 && matches!(z, 8 | 12 | 20 | 24));
        if post && self.sign(5, x, z) == 'V' {
          self.put(5, x, z, 'I');
        }
      }
    }
    for x in [129, 135] {
      self.two(5, x, 1, 'V');
    }
    self.both(5, 130, 134, 1, 2, 'G');
    self.fill(5, 103, 124, 8, 24, '#');
    self.fill(5, 104, 123, 9, 23, '.');
    self.fill(5, 124, 124, 3, 29, '#');
    self.fill(5, 124, 124, 13, 19, 'O');
    self.both(5, 117, 124, 3, 8, '#');
    self.both(5, 118, 123, 4, 6, '.');
    self.flights(4, 118..124, 4, 6);
    self.both(5, 124, 124, 4, 6, 'D');
    self.fill(5, 138, 141, 14, 18, 'a');
    self.fill(5, 137, 137, 14, 18, '\\');
    self.both(5, 137, 138, 9, 9, 'T');
    self.put(5, 137, 9, 't');
    self.two(5, 137, 10, 'h');
    self.two(5, 127, 10, 'B');
    self.two(5, 127, 11, 'B');
    self.two(5, 143, 10, 'h');
    self.two(5, 129, 3, '*');
    self.two(5, 141, 12, '*');
    self.fill(5, 104, 108, 10, 22, 'a');
    self.fill(5, 109, 109, 10, 22, '/');
    for x in [104, 109, 113, 117, 121] {
      self.two(5, x, 9, 'I');
    }
    // port: folded cloth
    for x in [110, 111, 112, 118, 119, 120] {
      self.put(5, x, 9, 'F');
    }
    for x in [114, 115, 116] {
      self.put(5, x, 9, 'q');
      self.put(5, x, 23, 'F');
    }
    self.put(5, 115, 10, 'q');
    self.put(5, 122, 9, 'w');
    self.put(5, 123, 9, 'w');
    self.put(5, 123, 10, 'w');
    // starboard: crates
    for x in [110, 111, 122, 123] {
      self.put(5, x, 23, 'q');
    }
    self.put(5, 112, 23, 'p');
    self.fill(5, 118, 120, 23, 23, 'T');
    self.put(5, 119, 22, 'h');
    self.run(5, 125, 126, 5, 5);
    self.run(5, 125, 126, 27, 27);
    self.run(5, 126, 127, 5, 27);
    self.run(5, 110, 136, 15, 17);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Row `z` of deck `d` from column `x0` to `x1`.
  fn row(decks: &ShipDecks, d: i32, z: i32, x0: i32, x1: i32) -> String {
    (x0..=x1).map(|x| decks.sign(d, x, z)).collect()
  }

  #[test]
  fn r600_the_plans_show_rows_of_the_drawings_of_the_design() {
    let decks = ShipDecks::drawn();
    // Deck 5, rows 10 and 16: the store, the opening, the bridge.
    assert_eq!(
      row(&decks, 5, 10, 100, 146),
      "QQQ#aaaaa/.....q.......w#.~B.........h.....h..V"
    );
    assert_eq!(
      row(&decks, 5, 16, 100, 146),
      "QQQ#aaaaa/~~~~~~~~~~~~~~O~~~~~~~~~~~~\\aaaa....V"
    );
    // Deck 4, row 16: the door of the sleepers' room is a leaf.
    assert_eq!(
      row(&decks, 4, 16, 100, 146),
      "#..hT.rooooooooooooooooooor..d................W"
    );
    // Deck 3, row 0: the gap in the rail between two posts.
    assert_eq!(row(&decks, 3, 0, 29, 43), "RRRI.......IRRR");
  }

  #[test]
  fn r600_the_lane_of_the_map_has_25_cells_and_ends_at_the_gold() {
    let way = lane();
    assert_eq!(way.len(), 25);
    assert_eq!((way[0], way[24]), ((108, 18), (128, 16)));
    let decks = ShipDecks::drawn();
    assert!(way.iter().all(|&(x, z)| decks.sign(3, x, z) == 'n'));
    assert_eq!(decks.sign(3, 129, 16), 'N');
  }
}
