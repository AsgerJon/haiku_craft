//! The drawings of the houses of the town, storey by storey as one sees them
//! from above with the roof taken off (docs/dragon_design.md, 9 and 19;
//! R642). All of them are our own (APPROX, R642).
//!
//! One sign stands for the whole column of a storey. `TownSketch::draw` has
//! the walls, and `TownSketch::sign` what stands on a floor:
//!
//! | sign | column | sign | column |
//! |---|---|---|---|
//! | `#` | wall | `T` `t` | table, with candles |
//! | `W` | wall with a window | `h` | chair |
//! | `D` | open doorway, 3 high | `U` `u` | pillow, blanket |
//! | `O` | open to the beam | `B` | shelf, 3 high |
//! | `o` `/` | opening, head of a stair | `c` `b` `p` | chest, barrel, pot |
//! | `-` | rail | `q` `Q` | crate, two of them |
//! | `1` to `5` | a stair to the east | `y` `J` | bale, a log |
//! | `*` | End Rod | `k` `L` `e` | stove, loom, lectern |
//! | `~` `z` | carpet, rug | `n` | three chains |
//!
//! The office is 4 wider than in the design: the owner wants room at the
//! end of a stair, and with 13 there were 3 free cells before its foot and
//! behind its head. Now there are 5. It has a second doorway besides, to the
//! south, where a way ends.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The office of the harbour master, down on the ground.
pub(crate) const OFFICE: &[&str] = &[
  "####WWW###WWW####",
  "#.....12345.....#",
  "#.....12345.....#",
  "#...............#",
  "W.Th......T...BB#",
  "W.TT.....hT.....D",
  "W.Th......T.....D",
  "#.........t.....D",
  "#.qq..........p.#",
  "#.qJ...*......Bk#",
  "####WWW#DDD#WW###",
];

/// The lookout over it, with the log at the window to the cloth.
pub(crate) const LOOKOUT: &[&str] = &[
  "####WWW###WWW####",
  "#....-oooo/.....#",
  "#....-oooo/.....#",
  "W....-----......W",
  "W.BB............W",
  "#.B.....TTT.....#",
  "W.......TtT...e.W",
  "W.......hhh.....W",
  "#.uU..........p.#",
  "#.............*.#",
  "##WWWWWWWWWWWWW##",
];

/// The waiting hall. One chair stands out of line.
pub(crate) const HALL: &[&str] = &[
  "####WW###WWW###WW####",
  "#...................#",
  "#.hhhhhhh...hhhhhhh.#",
  "#...................#",
  "#.hhhhhhh...hhhhhhh.#",
  "D...................#",
  "D...................W",
  "D.........*.........W",
  "D...................#",
  "#.hhhhhhh...hhhhhhh.#",
  "#...................#",
  "#.hhhhhh.h..hhhhhhh.#",
  "#p.................q#",
  "#....~~~~~~~~~...qqq#",
  "####WWWDDDDDDDWWW####",
];

/// The baggage shed, with what nobody came for.
pub(crate) const BAGGAGE: &[&str] = &[
  "#####WW#####WW#####WW#######",
  "#..........................#",
  "#.qQq..qQq..QqQ..qQq..Qqb..#",
  "#.QqQ..QQq..qQq..Qqq..qQb..#",
  "#.qQq..qQQ..QqQ..QQq..Qqq..#",
  "#..........................#",
  "D...........*.......*......#",
  "D..........................W",
  "D..........................W",
  "D...........*..............#",
  "#..........................#",
  "#.QqQ..qQq..Qqq..p......h..#",
  "#.qQQ..Qqq..qQQ.......pT...#",
  "#.QqQ..qQq..QQq......k.t...#",
  "######OOOOO####WWW##########",
];

/// The cloth loft: sails and wings were one cloth.
pub(crate) const LOFT: &[&str] = &[
  "####WWW#####WWW####",
  "#..yy...yy...yy...#",
  "#..yy...yy...yy...#",
  "#.................#",
  "#..n..n..n..n..n..#",
  "W.................W",
  "W..TTTTTTTTTTTTT..W",
  "#..TtTTTTTTTTTtT..#",
  "#..h...h...h...h..#",
  "#.................#",
  "D......*...*......#",
  "D.................W",
  "D.................W",
  "#.................#",
  "#..L..L..L..L..L..#",
  "#..h..h..h..h..h..#",
  "W.................W",
  "W..JJJJJJJJJJJJ...W",
  "#..JJJJJJJJJJJJ...#",
  "#.................#",
  "#.BBB..c....yyyy..#",
  "#.BBB.......yyyy..#",
  "######WWW#WWW######",
];

/// The three cottages: one for two, one with children, one that is swept.
pub(crate) const COTTAGES: [&[&str]; 3] = [
  &[
    "###WW####",
    "#UU.BB.k#",
    "#uu....k#",
    "W.......#",
    "W..Th...#",
    "#..T..p.#",
    "#..*....#",
    "###DD####",
  ],
  &[
    "###WW####",
    "#Uu...kk#",
    "#......b#",
    "W..zzz..#",
    "W..zpz..#",
    "#Uu..T..#",
    "#...*..c#",
    "###DD####",
  ],
  &[
    "###WW####",
    "#.......#",
    "#.......#",
    "W.......#",
    "W....h..#",
    "#.......#",
    "#p......#",
    "###DD####",
  ],
];

/// The shed of the yard.
pub(crate) const YARD: &[&str] = &[
  "####WWW####",
  "#Jy.....kk#",
  "#J......kk#",
  "W..TTTT...#",
  "W..TtTT...#",
  "#...h.....#",
  "#.*.....qq#",
  "###DDDD####",
];

/// What the keeper left in the seven storeys of the lighthouse, along the
/// wall that no stair touches: the row at the wall, then the one before it.
pub(crate) const KEEPER: [[&str; 2]; 7] = [
  ["*.QqQ....BB..", "..q.........."],
  ["QqQQ.qQ....*.", "q..Q........."],
  ["p.Uu...B..*..", ".zzzz........"],
  ["*kk.q.TT...p.", ".......h....."],
  ["BB..TtT..BB*.", ".....h......."],
  ["*.yy.Qq.yy...", "..y.....y...."],
  ["qQ.TT.....*..", "...h........."],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r642_every_drawing_is_a_rectangle() {
    let single = [OFFICE, LOOKOUT, HALL, BAGGAGE, LOFT, YARD];
    for rows in single.into_iter().chain(COTTAGES) {
      let wide = rows[0].len();
      assert!(rows.iter().all(|row| row.len() == wide), "{rows:?}");
    }
    for rows in KEEPER {
      assert!(rows.iter().all(|row| row.len() == 13), "{rows:?}");
    }
    assert_eq!(OFFICE.len(), LOOKOUT.len(), "one over the other");
    assert_eq!(OFFICE[0].len(), LOOKOUT[0].len());
  }
}
