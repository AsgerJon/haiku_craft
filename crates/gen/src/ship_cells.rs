//! ShipCells: the roles of all cells of the great End ship while she
//! sleeps, and the cells of the sails that fall when she wakes
//! (docs/end_ship_design.md, 19, "from the plans to the blocks"; R600).
//!
//! A port of the program of the design, line by line, in the order of the
//! program: a later write overwrites an earlier one. The whole ship is our
//! own (APPROX, R600).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ship_decks::ShipDecks;
use crate::ship_form::{h1, h2, h4, half, hw, rim, skin};
use crate::ship_form::{Half, LEN, MID, ROWS};
use crate::ship_role::ShipRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lowest cell of the table. The rows -6 to -1 across hold nothing but
/// the gangway.
pub(crate) const LOW: [i32; 3] = [0, 0, -6];

/// The cells of the table along each axis.
pub(crate) const SIZE: [i32; 3] = [LEN, 75, 39];

/// The first and the last column of the gangway and of the pier.
pub(crate) const PIER_X: (i32, i32) = (33, 39);

/// The layer of the hook of the great wings and its column and row, `MOUNT`
/// of the program.
const MOUNT: [i32; 3] = [104, 42, 16];

/// The wings of lamps on the front of the loft, from the top row down:
/// `SIGN` of the program.
const SIGN: [&str; 6] = [
  ".XX.......XX.",
  "XXXX.....XXXX",
  "XXXXX...XXXXX",
  ".XXXXX.XXXXX.",
  "...XXX.XXX...",
  ".....X.X.....",
];

/// One mast with its yard: `SAILS` of the program.
type Mast = (i32, i32, i32, &'static [i32]);

/// The three masts, each as its column, its top, its yard and the depths of
/// its sail from the mast outward: `SAILS` of the program.
const SAILS: [Mast; 3] = [
  (44, 58, 50, &[3, 5, 8, 10, 11, 12, 12, 10, 7]),
  (
    74,
    74,
    64,
    &[3, 6, 9, 11, 13, 15, 16, 17, 18, 18, 17, 14, 10],
  ),
  (92, 64, 56, &[3, 6, 8, 10, 12, 13, 14, 14, 13, 11, 8]),
];

/// The depths of the sails at both ends of the arch on the bow, from 6 rows
/// beside the middle outward.
const ARCH_SAILS: [i32; 7] = [6, 9, 11, 12, 12, 10, 7];

/// Lamps in a ceiling: `CEIL` of the program.
type Ceiling = (i32, i32, &'static [i32], &'static [i32]);

/// The ceiling lamps, each group as the deck, the layers above its floor,
/// the columns, and the rows of one side: `CEIL` of the program.
const CEIL: [Ceiling; 12] = [
  (1, 5, &[50, 62, 74, 86, 104, 120], &[8]),
  (
    2,
    5,
    &[10, 18, 28, 35, 43, 49, 55, 88, 94, 103, 121, 127, 134],
    &[10],
  ),
  (2, 5, &[68, 75, 82], &[7, 16]),
  (2, 5, &[92, 147], &[16]),
  (3, 5, &[6, 14], &[11]),
  (3, 5, &[104, 116, 128, 140], &[8]),
  (3, 11, &[110, 118, 126], &[13]),
  (4, 5, &[132, 137, 142], &[12]),
  (4, 5, &[117], &[5]),
  (5, 5, &[127, 133, 139, 144], &[8, 11]),
  (5, 5, &[132], &[3]),
  (5, 13, &[109, 115, 121], &[12]),
];

/// The columns of the ribs on the outside of the hull.
const RIBS: [i32; 13] =
  [8, 23, 31, 39, 51, 64, 75, 85, 100, 112, 124, 136, 144];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cells of the ship asleep: `B` of the program, from the end of the
/// gangway to starboard, and `SAILCELLS`.
pub(crate) struct ShipCells {
  /// The role of each cell of the box from `LOW`, `SIZE` wide, by layer,
  /// then by row, then by column; `None` where the plan writes nothing.
  roles: Vec<Option<ShipRole>>,
  /// Each cell of the sails with its row, counted from 0 under the yard.
  /// Row 0 is there while she sleeps; the others fall when she wakes.
  sails: Vec<([i32; 3], i32)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The layer of the floor of deck `d`: `FL` of the program.
pub(crate) fn floor_of(d: i32) -> i32 {
  2 + 6 * d
}

/// The lamps of the vein from the loom to the Heart, in the order in which
/// they light: `CONDUIT` of the program.
pub(crate) fn conduit() -> Vec<[i32; 3]> {
  let mut out: Vec<[i32; 3]> =
    (32..=37).rev().map(|y| [104, y, 16]).collect();
  out.extend((104..135).map(|x| [x, 31, 16]));
  out.extend((19..=30).rev().map(|y| [134, y, 16]));
  out.extend((113..=133).rev().map(|x| [x, 19, 16]));
  out
}

/// The second branch of the vein, from the loom along the runner to the
/// front window, one row of lamps after the other: `BRANCH` of the program.
pub(crate) fn branch() -> Vec<Vec<[i32; 3]>> {
  let mut out: Vec<Vec<[i32; 3]>> = Vec::new();
  for x in 106..109 {
    out.push([14, 18].map(|z| [x, 33, z]).to_vec());
  }
  for x in 110..137 {
    out.push([14, 18].map(|z| [x, 32, z]).to_vec());
  }
  for x in 137..146 {
    out.push([13, 19].map(|z| [x, 32, z]).to_vec());
  }
  for y in 33..38 {
    out.push([12, 20].map(|z| [146, y, z]).to_vec());
  }
  out.push((12..21).map(|z| [145, 38, z]).collect());
  out
}

/// The place of the cell in the table, or `None` outside it.
fn index(x: i32, y: i32, z: i32) -> Option<usize> {
  let at = [x - LOW[0], y - LOW[1], z - LOW[2]];
  if !(0..3).all(|a| (0..SIZE[a]).contains(&at[a])) {
    return None;
  }
  Some(((at[1] * SIZE[2] + at[2]) * SIZE[0] + at[0]) as usize)
}

impl ShipCells {
  /// The cells of the ship of the five plans.
  pub(crate) fn built() -> ShipCells {
    let decks = ShipDecks::drawn();
    let [w, h, d] = SIZE;
    let mut cells = ShipCells {
      roles: vec![None; (w * h * d) as usize],
      sails: Vec::new(),
    };
    cells.hull();
    for d in 1..=5 {
      for z in 0..ROWS {
        for x in 0..LEN {
          cells.column(d, x, z, decks.sign(d, x, z));
        }
      }
    }
    cells.under_the_hatch_stair();
    cells.roofs(&decks);
    cells.heart();
    cells.loom_and_vein();
    cells.masts_and_sails();
    cells.ceiling_lamps();
    cells.dress(&decks);
    cells.loft();
    cells.bow();
    cells.gangway();
    cells
  }

  /// `at` of the program: the role of a cell, `None` where the plan writes
  /// nothing and outside the table.
  pub(crate) fn at(&self, x: i32, y: i32, z: i32) -> Option<ShipRole> {
    self.roles[index(x, y, z)?]
  }

  /// The cells that play `role`, by column, then by layer, then by row.
  pub(crate) fn of_role(&self, role: ShipRole) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for x in LOW[0]..LOW[0] + SIZE[0] {
      for y in LOW[1]..LOW[1] + SIZE[1] {
        for z in LOW[2]..LOW[2] + SIZE[2] {
          if self.at(x, y, z) == Some(role) {
            out.push([x, y, z]);
          }
        }
      }
    }
    out
  }

  /// Each cell of the sails with its row under the yard.
  pub(crate) fn sails(&self) -> &[([i32; 3], i32)] {
    &self.sails
  }

  /// `setb` of the program.
  ///
  /// # Panics
  ///
  /// When the cell lies outside the table, which no line of the program
  /// writes.
  fn set(&mut self, x: i32, y: i32, z: i32, role: ShipRole) {
    let i = index(x, y, z)
      .unwrap_or_else(|| panic!("({x}, {y}, {z}) is beside the ship"));
    self.roles[i] = Some(role);
  }

  /// `swap` of the program with one old role: `new` in place of `old`,
  /// and nothing where the cell plays another role.
  fn swap(
    &mut self,
    (x, y, z): (i32, i32, i32),
    old: ShipRole,
    new: ShipRole,
  ) {
    if self.at(x, y, z) == Some(old) {
      self.set(x, y, z, new);
    }
  }

  /// The hull: keel, skin and the floors of the decks inside it.
  fn hull(&mut self) {
    use ShipRole::{Air, BeamX, Bricks, Obsidian, Purpur};
    for y in 0..21 {
      for x in 0..LEN {
        let h = half(x, y);
        for dz in -h..=h {
          let z = MID + dz;
          let edge = [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)]
            .into_iter()
            .any(|(a, b)| (b - MID).abs() > half(a, y));
          let low = y == 0 || dz.abs() > half(x, y - 1);
          let mut s = if y <= 1 { Obsidian } else { Purpur };
          if y == 14 {
            s = Bricks;
          }
          if y == 20 {
            s = BeamX;
          }
          let solid = edge || low || matches!(y, 8 | 14 | 20);
          self.set(x, y, z, if solid { s } else { Air });
        }
      }
    }
  }

  /// `column` of the program: the sign `c` of deck `d` as its floor and the
  /// five cells above it.
  fn column(&mut self, d: i32, x: i32, z: i32, c: char) {
    use ShipRole as R;
    if c == ' ' {
      return;
    }
    let f = floor_of(d);
    for y in f + 1..f + 6 {
      self.set(x, y, z, R::Air);
    }
    let floor = match c {
      '#' | 'I' | 'W' | 'V' | 'X' | 'd' | 'D' | 'O' | 'l' => R::Purpur,
      'H' | 'R' | 'Q' => R::Purpur,
      'C' | 'E' | 'k' => R::EndStone,
      'K' => R::Black,
      'n' => R::Lamp,
      'N' => R::Gold,
      'G' => R::Glass,
      ':' => R::BeamX,
      'o' => R::Air,
      _ => R::Bricks,
    };
    // The floor under `S` is the top step of the flight below.
    if c != 'S' {
      self.set(x, f, z, floor);
    }
    if c == 'Q' {
      for y in f + 1..f + 6 {
        let i = index(x, y, z).expect("a roof lies inside the table");
        self.roles[i] = None;
      }
    }
    let above: &[R] = match c {
      '#' => &[R::Purpur; 5],
      'l' => &[R::Purpur, R::Purpur, R::Lamp, R::Purpur, R::Purpur],
      'I' | 'M' => &[R::Pillar; 5],
      'W' => &[R::Purpur, R::Glass, R::Glass, R::Glass, R::Purpur],
      'V' => &[R::Glass; 5],
      'D' => &[R::Air, R::Air, R::Air, R::Purpur, R::Purpur],
      'd' => &[R::Door, R::Door, R::Purpur, R::Purpur, R::Purpur],
      'X' => {
        &[R::IronDoor, R::IronDoor, R::Purpur, R::Purpur, R::Purpur]
      }
      // R632: three rows of a wing gate.
      'H' => {
        &[R::WingGate, R::WingGate, R::WingGate, R::Purpur, R::Purpur]
      }
      'r' => &[R::Rail],
      'R' => &[R::Purpur],
      'B' => &[R::Shelf; 3],
      '~' => &[R::Runner],
      'Z' => &[R::Rug],
      'C' => &[R::Chorus, R::Chorus, R::Chorus, R::ChorusFlower],
      'E' => &[R::ChorusFlower],
      'a' => &[R::Dais],
      'F' => &[R::Bale, R::Plank, R::Bale],
      '/' => &[R::StairW],
      '\\' => &[R::StairE],
      // SOLID1 of the program
      'q' | 'J' => &[R::Crate],
      'w' => &[R::Bale],
      'b' => &[R::Barrel],
      'c' => &[R::Chest],
      'v' => &[R::Smoker],
      'p' => &[R::Pot],
      'e' => &[R::Lectern],
      'h' => &[R::Chair],
      'f' => &[R::BrazierOn],
      '*' => &[R::EndRod],
      'u' => &[R::Blanket],
      'U' => &[R::Pillow],
      'T' => &[R::Table],
      't' => &[R::Table, R::CandleOn],
      _ => &[],
    };
    for (y, &role) in (f + 1..).zip(above) {
      self.set(x, y, z, role);
    }
    if c == 'q' && (x + z) % 3 == 0 {
      self.set(x, f + 2, z, R::Crate);
    }
    if let Some(n) = c.to_digit(10) {
      let n = n as i32;
      for y in f + 1..f + n {
        self.set(x, y, z, R::Purpur);
      }
      self.set(x, f + n, z, R::Stair);
    }
  }

  /// The space under the two upper steps of the hatch stair, right through
  /// its side walls. So four cells lie before the door of the stores, and
  /// one walks round the back of the stair (R630).
  fn under_the_hatch_stair(&mut self) {
    for (x, top) in [(54, 19), (55, 18)] {
      for z in 12..21 {
        for y in 15..top {
          self.set(x, y, z, ShipRole::Air);
        }
      }
    }
  }

  /// The roof of the bridge and the high room of the loft.
  fn roofs(&mut self, decks: &ShipDecks) {
    for x in 0..LEN {
      for z in 0..ROWS {
        if matches!(decks.sign(5, x, z), ' ' | 'Q') {
          continue;
        }
        self.set(x, 38, z, ShipRole::Purpur);
        if (103..=124).contains(&x) && (8..=24).contains(&z) {
          for y in 38..46 {
            let e = matches!(x, 103 | 124) || matches!(z, 8 | 24);
            let role = if e { ShipRole::Purpur } else { ShipRole::Air };
            self.set(x, y, z, role);
          }
          self.set(x, 46, z, ShipRole::Purpur);
        }
      }
    }
  }

  /// `heart` of the program: the Heart in its well, which is open from the
  /// hold to the ceiling of deck 2.
  fn heart(&mut self) {
    use ShipRole::{Amethyst, Froglight, Lamp, Obsidian, VioletGlass};
    /// The reach of the Heart at each layer from 9 to 19.
    const REACH: [i32; 11] = [4, 3, 2, 3, 4, 4, 4, 4, 3, 2, 1];
    for x in 109_i32..116 {
      for z in 13_i32..20 {
        for (y, w) in (9..20).zip(REACH) {
          let r = (x - 112).abs() + (z - 16).abs();
          if r > w {
            continue;
          }
          let mut b = if y <= 10 { Obsidian } else { Amethyst };
          if y >= 12 && r == w && (x + y + z) % 2 == 0 {
            b = Lamp;
          }
          if matches!(y, 13..=15) {
            let axis = x == 112 || z == 16;
            if matches!(r, 1 | 2) || (matches!(r, 3 | 4) && axis) {
              b = VioletGlass;
            }
            if r == 0 {
              b = Froglight;
            }
          }
          self.set(x, y, z, b);
        }
      }
    }
  }

  /// The vein with its second branch, the loom with its chests, the hook of
  /// the great wings, and the lamps on the front of the loft.
  fn loom_and_vein(&mut self) {
    use ShipRole::{Bars, BeamX, Chest, EndRod, Helm, Lamp, Loom};
    use ShipRole::{Pillar, Purpur, WingMount};
    for [x, y, z] in conduit() {
      self.set(x, y, z, Lamp);
    }
    self.set(141, 34, 16, Helm);
    self.set(105, 34, 16, Loom);
    self.set(105, 34, 18, Chest);
    self.set(105, 34, 14, Chest);
    self.set(MOUNT[0], MOUNT[1], MOUNT[2], WingMount);
    for z in [15, 17] {
      for y in [34, 35, 36] {
        self.set(105, y, z, Pillar);
      }
      self.set(105, 37, z, Purpur);
      self.set(105, 38, z, EndRod);
    }
    self.set(105, 37, 16, Lamp);
    self.set(105, 36, 16, Bars);
    self.set(105, 35, 16, Bars);
    for z in [11, 21] {
      self.set(104, 41, z, EndRod);
    }
    for z in [12, 20] {
      self.set(104, 34, z, EndRod);
    }
    // spare yards on the walls, lamps in the pillars
    for z in [9, 23] {
      for x in 110..121 {
        self.set(x, 39, z, BeamX);
      }
      for x in [109, 113, 117, 121] {
        self.set(x, 35, z, Lamp);
      }
    }
    for [x, y, z] in branch().into_iter().flatten() {
      self.set(x, y, z, Lamp);
    }
    // and lamps in the posts of the bridge
    for x in [129, 135, 141] {
      for z in 0..ROWS {
        for y in [34, 35] {
          self.swap((x, y, z), Pillar, Lamp);
        }
      }
    }
    for (i, row) in (0..).zip(SIGN) {
      for (j, c) in (0..).zip(row.chars()) {
        if c == 'X' {
          self.set(102, 44 - i, 10 + j, Lamp);
        }
      }
    }
  }

  /// Masts, yards and sails, and the arch before the front window.
  fn masts_and_sails(&mut self) {
    use ShipRole::{BeamZ, EndRod, Lamp, Pillar, Sail};
    let mut sails = Vec::new();
    for (x, top, yard, deep) in SAILS {
      for y in 21..top {
        self.set(x, y, 16, Pillar);
      }
      self.set(x, top, 16, EndRod);
      for (dz, &rows) in (0..).zip(deep) {
        if dz == 0 {
          continue;
        }
        for z in [16 - dz, 16 + dz] {
          self.set(x, yard, z, BeamZ);
          for r in 0..rows {
            sails.push(([x, yard - 1 - r, z], r));
          }
        }
      }
    }
    for z in [11, 21] {
      for y in 21..46 {
        self.set(148, y, z, Pillar);
      }
      self.set(148, 47, z, EndRod);
    }
    for z in 4..29 {
      self.set(148, 46, z, BeamZ);
    }
    for z in 12..21 {
      self.set(148, 45, z, Lamp);
    }
    for (dz, rows) in (6..).zip(ARCH_SAILS) {
      for r in 0..rows {
        for z in [16 - dz, 16 + dz] {
          sails.push(([148, 45 - r, z], r));
        }
      }
    }
    for &([x, y, z], r) in &sails {
      if r == 0 {
        self.set(x, y, z, Sail);
      }
    }
    self.sails = sails;
    for x in 147..153 {
      self.set(x, 20, 14, Lamp);
      self.set(x, 20, 18, Lamp);
    }
    for x in (26..99).step_by(6) {
      self.set(x, 20, 8, Lamp);
      self.set(x, 20, 24, Lamp);
    }
  }

  /// The ceiling lamps, only where there is air, and the parapets of the
  /// stern stairs.
  fn ceiling_lamps(&mut self) {
    use ShipRole::{Air, Lamp, Purpur};
    for (d, up, xs, zs) in CEIL {
      for &x in xs {
        for &z in zs {
          for w in [z, 32 - z] {
            self.swap((x, floor_of(d) + up, w), Air, Lamp);
          }
        }
      }
    }
    for x in 23..29 {
      for z in [0, 32, 4, 28] {
        if self.at(x, 25, z) == Some(Purpur) {
          self.set(x, 26, z, Purpur);
          self.set(x, 27, z, Purpur);
        }
      }
    }
  }

  /// The dress of the hull: ribs, bands, the rail that rises to the bow,
  /// the stern gallery and the portholes.
  fn dress(&mut self, decks: &ShipDecks) {
    use ShipRole::{Bricks, Glass, Lamp, Obsidian, Pillar, Purpur};
    for x in RIBS {
      for y in 8..20 {
        if half(x, y) >= 0 {
          let (port, starboard) = skin(x, y);
          self.set(x, y, port - 1, Pillar);
          self.set(x, y, starboard + 1, Pillar);
        }
      }
    }
    let bands: [(Half, i32, ShipRole); 5] = [
      (h1, 8, Obsidian),
      (h2, 14, Bricks),
      (hw, 20, Bricks),
      (h4, 26, Bricks),
      (h4, 32, Bricks),
    ];
    for x in 0..LEN {
      for z in 0..ROWS {
        for (h, y, b) in bands {
          if rim(h, x, z) {
            self.swap((x, y, z), Purpur, b);
          }
        }
        if rim(h4, x, z) && matches!(x, 108 | 116 | 124 | 132 | 140) {
          for y in 21..32 {
            self.swap((x, y, z), Purpur, Pillar);
          }
        }
        // the deck line rises to the bow
        if decks.sign(3, x, z) == 'R' {
          let rise = i32::from(x >= 78) + i32::from(x >= 90);
          for y in 22..22 + rise {
            self.set(x, y, z, Purpur);
          }
        }
      }
    }
    // the stern gallery, and lamps behind it
    for z in 8..25 {
      for y in 15..19 {
        self.set(2, y, z, if z % 4 == 0 { Pillar } else { Glass });
      }
    }
    for z in [10, 14, 18, 22] {
      self.set(4, 16, z, Lamp);
      self.set(4, 17, z, Lamp);
    }
    // portholes with a lamp behind
    for x in [12, 18, 28, 35].into_iter().chain((47..122).step_by(9)) {
      let (port, starboard) = skin(x, 11);
      self.set(x, 11, port, Glass);
      self.set(x, 11, port + 1, Lamp);
      self.set(x, 11, starboard, Glass);
      self.set(x, 11, starboard - 1, Lamp);
    }
  }

  /// The loft over the store: pillars, high windows, a stepped roof.
  fn loft(&mut self) {
    use ShipRole::{Bricks, EndRod, Glass, Pillar, Purpur};
    for x in 103..125 {
      for z in 8..25 {
        let side = matches!(z, 8 | 24);
        let end = matches!(x, 103 | 124);
        let post = matches!(x, 103 | 108 | 113 | 118 | 124);
        if (side && post) || (end && matches!(z, 12 | 20)) {
          for y in 39..46 {
            self.swap((x, y, z), Purpur, Pillar);
          }
        } else if side && x % 5 <= 1 && (110..123).contains(&x) {
          for y in [42, 43, 44] {
            self.set(x, y, z, Glass);
          }
        }
        if end || side {
          self.set(x, 46, z, Bricks);
        }
      }
    }
    for (i, b) in [(2, Purpur), (4, Bricks), (6, Purpur)] {
      for x in 103 + i..125 - i {
        for z in 8 + i..25 - i {
          self.set(x, 46 + i / 2, z, b);
        }
      }
    }
    for x in [109, 118] {
      self.set(x, 50, 16, EndRod);
    }
  }

  /// The bowsprit, the figurehead and her folded wings.
  fn bow(&mut self) {
    use ShipRole::{BeamX, EndRod, Feather, Gold, Pillar};
    for k in 0..8 {
      self.set(152 + k, 21 + k / 2, 16, BeamX);
    }
    self.set(159, 25, 16, EndRod);
    for y in 12..20 {
      self.set(156, y, 16, Pillar);
    }
    for y in 15..19 {
      self.set(157, y, 16, Feather);
    }
    self.set(157, 19, 16, Gold);
    for (i, low) in (0..).zip([16, 15, 14, 13, 12, 12]) {
      for y in low..20 {
        let x = 155 - i;
        if half(x, y) >= 0 {
          let (port, starboard) = skin(x, y);
          self.set(x, y, port - 1, Feather);
          self.set(x, y, starboard + 1, Feather);
        }
      }
    }
  }

  /// The posts of the gate and the gangway, the last six rows of the pier.
  fn gangway(&mut self) {
    use ShipRole::{EndRod, Pillar};
    for x in [32, 40] {
      for y in 21..24 {
        self.set(x, y, 0, Pillar);
      }
      self.set(x, 24, 0, EndRod);
    }
    for z in LOW[2]..0 {
      for x in PIER_X.0..=PIER_X.1 {
        for (y, role) in (20..).zip(pier_column(x, z)) {
          self.set(x, y, z, role);
        }
      }
    }
  }
}

/// The four cells of the pier at column `x` and row `z`, from its floor at
/// layer 20 up: seven wide, with a pair of End Rods on posts in every sixth
/// row. The pier of the land and the gangway are both made of it, so the
/// rows that exist twice are the same.
pub(crate) fn pier_column(x: i32, z: i32) -> [ShipRole; 4] {
  use ShipRole::{Air, Bricks, EndRod, Purpur};
  let side = x == PIER_X.0 || x == PIER_X.1;
  match (side, z % 6 == 0) {
    (true, true) => [Purpur, Purpur, EndRod, Air],
    (true, false) => [Purpur, Air, Air, Air],
    (false, _) => [Bricks, Air, Air, Air],
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
