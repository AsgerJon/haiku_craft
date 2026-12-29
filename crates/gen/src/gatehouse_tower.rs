//! GatehouseTower: the tower of the Gatehouse, from the plaza to the top
//! layer of the world, as a pure function of the cell and the site (R627).
//!
//! The owner's words: "The stronghold tower at the surface? I want that to
//! reach height limit." Design 7.1 asks for a tower "at least 24 high" with
//! "an open crown holding a fire that never goes out". The highest fire of
//! this one stands in the top layer of the Overworld at every site.
//!
//! Everything about its form is our own (APPROX): the design gives the
//! doorway, the open middle, the stone brick (14.1) and that no wall is flat
//! for more than 8 cells (14.2, T10). The parts, from below:
//!
//! * The foot: walls three cells thick, two arms to every corner, a porch
//!   round the door and a blind porch with a fire on the three other sides.
//!   The corners between the arms are filled and fall back in three steps
//!   (`FOOT`), so that the tower spreads where it meets the ground. On the
//!   lowest step burns a brazier.
//! * The shaft. It steps in three times. At every `BAY` rows a string course
//!   runs round all of it, with one window in each bay. A mullion of lit
//!   lamps stands in the middle of each window, so that at night the tower
//!   is a column of lights, and one looks out beside it. The arms of the
//!   corners have a panel in each bay with a lamp at its foot, or their
//!   edges would be lost in the dark. The bays under the crown are thrown
//!   together: tall windows, three to a side.
//! * The crown stands out on corbels. On it is a deck with a parapet, with
//!   eight gaps that end on a red sill, from which one leaps, and four
//!   pinnacles that carry a fire. Over the opening in its middle stands a
//!   lantern, and on the lantern burns the great fire. Its embers show in
//!   the vault of the lantern to who looks up from the plaza.
//! * Inside, the shaft is the mouth of the Well, open all the way, with the
//!   stair round it (`tower_stair.rs`).
//!
//! The crown hangs from the top of the world and the bays from the crown, so
//! that the upper tower is the same at every site. The foot takes up what is
//! left, and on a plaza close under the top there is a crown and a door.
//!
//! The rows from the plaza to the old crown row (`g` to `g + 24`) are in the
//! plan's table too: `PlanBuilder::tower` paints them there from here. The
//! rows over them are in no table: it would be three times as high, and the
//! plan takes some 90 ms to build as it is. `StrongholdPlan::role_at` asks
//! this type for them, and so does the writer, for the columns of its chunk.
//!
//! The drawings are of a tower on a plaza at y 64, made with the model that
//! this code was written from. `#` brick, `=` polished andesite, `O` lamp,
//! `%` grate, `*` brazier, `&` ember, `$` the accent, `m` a stair block as a
//! weathering, `w` the same upside down, `^v<>` a step of the stair and the
//! way down it.
//!
//! The south side from the top, and then its foot. The rows left out repeat
//! the bay of y 94 to 108, without the thick arms. A recess is drawn as the
//! wall behind it.
//!
//! ```text
//!  319 ..................*..................
//!  318 .................***.................
//!  317 ................*****................
//!  316 ...............*&&*&&*...............
//!  315 ...............#######...............
//!  314 ...............wwwwwww...............
//!  313 ...*.........mmmmmmmmmmm.........*...
//!  312 ...&........wwwwwwwwwwwww........&...
//!  311 ...&.........#####w#####.........&...
//!  310 ..mmm........####...####........mmm..
//!  309 ..###........###.....###........###..
//!  308 ..###........##.......##........###..
//!  307 ..###........##.......##........###..
//!  306 ..###........##.......##........###..
//!  305 ..###........##.......##........###..
//!  304 ..###........##.......##........###..
//!  303 ..###........##.......##........###..
//!  302 ..###........##.......##........###..
//!  301 ..###....*...*#.......#*...*....###..
//!  300 ..###....#...##.......##...#....###..
//!  299 .m###.##.#...####.m.####...#.##.###m.
//!  298 .#########...###########...#########.
//!  297 .##===#===$$$=#===#===#=$$$===#===##.
//!  296 ..wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww..
//!  295 ...ww#wwwwwwwwwwwwwwwwwwwwwwwww#ww...
//!  294 ....www##ww###w###w###w###ww##www....
//!  293 .....ww##ww#O#w#O#w#O#w#O#ww##ww.....
//!  292 ......ww####O###O#w#O###O####ww......
//!  291 ......#w##########w##########w#......
//!  290 ......#########################......
//!  289 .....===========================.....
//!  288 ......#########################......
//!  287 ......###w#################w###......
//!  286 ......##########mmmmm##########......
//!  285 ......############O############......
//!    :
//!  262 ......###########%O%###########......
//!  261 ......###O######wwwww######O###......
//!  260 ......#########################......
//!  259 .....===========================.....
//!    :
//!  112 ....#############%O%#############....
//!  111 ....####OO######wwwww######OO####....
//!  110 ...mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm...
//!  109 ..=================================..
//!  108 ...###############################...
//!  107 ...#####w###################w#####...
//!  106 ...#############mmmmm#############...
//!  105 ...###############O###############...
//!  104 ...##############%O%##############...
//!  103 ...##############%O%##############...
//!  102 ...##############%O%##############...
//!  101 ...##############%O%##############...
//!  100 ...##############%O%##############...
//!   99 ...##############%O%##############...
//!   98 ...##############%O%##############...
//!   97 ...##############%O%##############...
//!   96 ...##m##O#######wwwww#######O##m##...
//!   95 ...#mm#########################mm#...
//!   94 ..=================================..
//!    :
//!   82 ...##############%O%##############...
//!   81 ...mmm##O#######wwwww#######O##mmm...
//!   80 ..mmmmm#######################mmmmm..
//!   79 .===================================.
//!   78 ..#################################..
//!   77 ..######w###################w######..
//!   76 ..#################################..
//!   75 ..#################################..
//!   74 ..#################################..
//!   73 ..#################################..
//!   72 ..##O###########################O##..
//!   71 .*#################################*.
//!   70 .#mmmmm#######################mmmmm#.
//!   69 .======######*#########*######======.
//!   68 .#######O###################O#######.
//!   67 .###################################.
//!   66 .##########mm###########mm##########.
//!   65 .################%%%################.
//!   64 .################%%%################.
//! ```
//!
//! Cross-sections, the northern half of each with the axis in the last row.
//! The foot (y 73):
//!
//! ```text
//! .....................................
//! .....................................
//! ..##.##.......................##.##..
//! ..######.##...............##.######..
//! ...########...............########...
//! ..#########...#.......#...#########..
//! ..################.################..
//! ...###########O#######O###########...
//! ....##########.#######.##########....
//! ...######..............#====######...
//! ...######..............#==O=######...
//! ......###..............#====###......
//! ......###..............#====###......
//! ......###..............#vvvv###......
//! .....##O...............#.....O##.....
//! ......###..............%....###......
//! ......###...................###......
//! ......###...................###......
//! .......##...................##.......
//! ```
//!
//! The shaft under the crown (y 270):
//!
//! ```text
//! .....................................
//! .....................................
//! .....................................
//! .....................................
//! .....................................
//! .....................................
//! ........#.#...#.......#...#.#........
//! ........###...#.#...#.#...###........
//! ......######O#.##%O%##.#O######......
//! .......##...................##.......
//! ......###...................###......
//! ........#...................#........
//! ........O...................O........
//! ........#...................#........
//! ......##.....................##......
//! ........#...................#........
//! .......##...................##.......
//! ........%...................%........
//! ........O...................O........
//! ```
//!
//! The corbels (y 294):
//!
//! ```text
//! .....................................
//! .....................................
//! .....................................
//! .....................................
//! ....www..ww...w...w...w...ww..www....
//! ....w##..##...#...#...#...##..##w....
//! ....w######...#...#...#...######w....
//! ......#####...#...#...#...#####......
//! ......########.#######.########......
//! ....w####......w>...........####w....
//! ....w####......w>...........####w....
//! ........#......w>...........#........
//! ........#......w>...........#........
//! ........#......###%.........#........
//! ....w###.....................###w....
//! ........#...................#........
//! ........#...................#........
//! ........#...................#........
//! ....w####...................####w....
//! ```
//!
//! What stands on the deck (y 298), whole, for the head of the stair, the
//! rails and the balconies over the opening:
//!
//! ```text
//! .....................................
//! ..................#..................
//! ..########...###########...########..
//! ..###...........................###..
//! ..###...........................###..
//! ..#...............................#..
//! ..#...............................#..
//! ..#...............................#..
//! ..#..........#####................#..
//! ..#...............#...............#..
//! ..................#..................
//! ..................#..................
//! ..................#..................
//! ..#..........######.####..........#..
//! ..#..........##.%...%.##..........#..
//! ..#..........#..%%%%%..#..........#..
//! ..#..........#%%.....%%#..........#..
//! ..#............%.....%............#..
//! .##............%.....%............##.
//! ..#............%.....%............#..
//! ..#..........#%%.....%%#..........#..
//! ..#..........#..%%%%%..#..........#..
//! ..#..........##.%...%.##..........#..
//! ..#..........####...####..........#..
//! .....................................
//! .....................................
//! .....................................
//! ..#...............................#..
//! ..#...............................#..
//! ..#...............................#..
//! ..#...............................#..
//! ..#...............................#..
//! ..###...........................###..
//! ..###...........................###..
//! ..########...###########...########..
//! ..................#..................
//! .....................................
//! ```

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionHeights, Direction};

use crate::cell_box::CellBox;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::{StrongholdSite, TOP_RISE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// The figures to turn first when the tower looks wrong in the game. All of
// them are APPROX.
//
// Too bulky: `FOOT`, then `ARMS`, then `EDGE`. Too bare or too busy: `BAY`,
// then `BELFRY`. Too dark: `LAMP_EVERY`, then `BAY`. Too worn or too clean:
// `WORN_FOOT`, `WORN_ROWS`.

/// The ring of the outer face of the wall in each stage, from the foot up.
/// Its inner face is always `WALL`.
pub(crate) const BODY: [i32; 4] = [12, 11, 11, 10];

/// The ring to which the two arms of each corner reach, in each stage. The
/// marks on the plaza begin at ring 16.
pub(crate) const ARMS: [i32; 4] = [15, 14, 13, 12];

/// The rings of the three steps of the foot's corners, from below. They
/// stand 12 cells and more from the middle of a side, beside the marks.
pub(crate) const FOOT: [i32; 3] = [17, 16, 14];

/// The ring to which the strips beside the windows reach, in each stage.
pub(crate) const STRIPS: [i32; 4] = [13, 12, 12, 12];

/// The ring of the parapet of the crown.
pub(crate) const EDGE: i32 = 16;

/// The rows from one string course to the next.
pub(crate) const BAY: i32 = 15;

/// The bays under the crown that share one row of tall windows.
pub(crate) const BELFRY: i32 = 2;

/// The rows from one lamp in the niches of the wall to the next.
pub(crate) const LAMP_EVERY: i32 = 4;

/// The rows over the deck's floor blocks where the tower is short of rows.
pub(crate) const CROWN: i32 = 16;

/// The rows more that the lantern and the pinnacles take everywhere else.
pub(crate) const LIFT: i32 = 6;

/// The rows of the corbels under the deck.
pub(crate) const CORBELS: i32 = 8;

/// The share of worn bricks at the foot of the tower, in percent: the decay
/// is "heavy near the surface" (design 14.1).
pub(crate) const WORN_FOOT: i32 = 40;

/// The rows over the plaza after which no brick is worn.
pub(crate) const WORN_ROWS: i32 = 90;

// The figures that hang together with the plan of the stronghold.

/// The ring of the inner face of the wall: the tower is 19 by 19 inside, as
/// the shaft under it is (design 8.2).
pub(crate) const WALL: i32 = 10;

/// Half the side of the tower's box: a ring of air lies round all that
/// stands out from the crown.
pub(crate) const REACH: i32 = EDGE + 2;

/// How far from the middle of a side the arms of the corners begin.
const ARM_IN: i32 = 8;

/// How far from the middle of a side the strips stand, and in the wall
/// behind each of them the niche.
const STRIP: i32 = 4;

/// The stages of the shaft are fifths of it: three, and the last double.
const STAGES: i32 = 5;

/// The rows over the plaza under which no corbel stands.
const DOOR_ROWS: i32 = 5;

/// The rows over the plaza that hold the porch, and no string course.
const PORCH_ROWS: i32 = 11;

/// The rows of the lowest step of the foot's corners. The other two end
/// under the first and the second string course.
const FOOT_ROWS: i32 = 6;

/// How far from the middle of a side the slit in a corner of the foot is.
const SLIT: i32 = 14;

/// The rows of the plinth, its weathering not counted.
const PLINTH: i32 = 2;

/// The rows over the plaza that must be left under the tall windows.
const TALL_FROM: i32 = 14;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The tower of one stronghold (R627). Cheap to make: it holds the heights
/// of its zones, no cell.
///
/// Local coordinates are those of the plan: `u` east and `v` south of the
/// axis, `y` absolute. A cell's ring is its greater distance from the axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GatehouseTower {
  /// The axis of the stronghold, `(x, z)`.
  axis: (i32, i32),
  /// The walking level of the plaza.
  pub(crate) g: i32,
  /// The top layer of the world, where the highest fire stands.
  top: i32,
  /// The rows by which the lantern and the pinnacles are higher, 0 to
  /// `LIFT`.
  pub(crate) lift: i32,
  /// The layer of the floor blocks of the deck.
  deck: i32,
  /// The layer of the string course from which the corbels rise.
  corbel: i32,
  /// The string courses over which the tower steps in.
  edges: [i32; 3],
  /// The lowest string course.
  first: i32,
  /// The last layer of each step of the foot's corners.
  foot: [i32; 3],
  /// The flights of the stair.
  pub(crate) flights: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GatehouseTower {
  /// The tower of the stronghold at `site`.
  ///
  /// # Panics
  ///
  /// When the plaza lies so high that not even the least tower fits under
  /// the top of the world, which the fit of a site rules out.
  pub fn of(site: &StrongholdSite) -> GatehouseTower {
    let (g, top) = (site.g, DimensionHeights::OVERWORLD.max_y());
    let spare = top - TOP_RISE - g;
    assert!(spare >= 0, "no tower fits over a plaza at {g}");
    let lift = LIFT.min(spare);
    let deck = top - CROWN - lift;
    let mut tower = GatehouseTower {
      axis: site.axis,
      g,
      top,
      lift,
      deck,
      corbel: (deck - CORBELS).max(g + DOOR_ROWS),
      edges: [0; 3],
      first: 0,
      foot: [0; 3],
      flights: GatehouseTower::flights_for(deck + 1 - g),
    };
    let shaft = tower.corbel - g;
    let edges = [1, 2, 3].map(|k| tower.line_over(g + shaft * k / STAGES));
    tower.edges = edges;
    tower.first = tower.line_over(g + PORCH_ROWS + 1);
    let steps = [g + FOOT_ROWS - 1, tower.first, tower.first + BAY];
    tower.foot = steps.map(|y| y.min(edges[0]));
    tower
  }

  /// Every cell of which the tower has a say, the air round it included.
  pub fn bounds(&self) -> CellBox {
    let (x, z) = self.axis;
    CellBox::new(
      [x - REACH, self.g, z - REACH],
      [x + REACH, self.top, z + REACH],
    )
  }

  /// The layer of the floor blocks of the deck on the crown: one stands on
  /// it with the feet one higher.
  pub fn deck(&self) -> i32 {
    self.deck
  }

  /// What the cell `p` is for, or `None` outside `bounds`.
  pub fn role_at(&self, p: BlockPos) -> Option<StrongholdRole> {
    let (u, v) = (p.x - self.axis.0, p.z - self.axis.1);
    let ring = u.abs().max(v.abs());
    if ring > REACH || p.y < self.g || p.y > self.top {
      return None;
    }
    Some(if p.y >= self.deck {
      self.crown(u, p.y - self.deck, v)
    } else if ring < WALL {
      self.inside(u, p.y, v)
    } else {
      self.shell(u, p.y, v)
    })
  }

  /// The share of worn bricks in the layer `y`, in percent (design 14.1):
  /// `WORN_FOOT` on the plaza, and none from `WORN_ROWS` over it.
  pub(crate) fn worn_at(&self, y: i32) -> u8 {
    let left = (WORN_ROWS - (y - self.g)).clamp(0, WORN_ROWS);
    u8::try_from(WORN_FOOT * left / WORN_ROWS).expect("a share")
  }

  /// The first string course at or over the layer `y`, and the highest one
  /// for a layer in the corbels.
  fn line_over(&self, y: i32) -> i32 {
    self.corbel - (self.corbel - y) / BAY * BAY
  }

  /// Whether a string course lies in the layer `y`.
  fn is_line(&self, y: i32) -> bool {
    y > self.g + PORCH_ROWS
      && y <= self.corbel
      && (self.corbel - y) % BAY == 0
  }

  /// The stage, 0 to 3, to which the layer `y` belongs.
  fn stage(&self, y: i32) -> usize {
    self.edges.iter().filter(|&&edge| y > edge).count()
  }

  /// The cell of the wall and of all that stands out from it, under the
  /// deck: the ring is `WALL` or more.
  fn shell(&self, u: i32, y: i32, v: i32) -> StrongholdRole {
    use StrongholdRole as R;
    let (a, b) = folded(u, v);
    let (h, stage) = (y - self.g, self.stage(y));
    let body = BODY[stage];
    if door_open(u, h, v) {
      return R::Air;
    }
    if v == WALL && b == 2 && h == 1 {
      // The lamps on both sides of the door, seen from within.
      return R::Lamp;
    }
    if b == STRIP && a <= WALL + 1 {
      return self.niche(u, y, v);
    }
    if in_porch(u, h, v) {
      return R::Brick;
    }
    if v == 14 && b == 5 && h == 5 {
      // The braziers on the shoulders of the porch.
      return R::Fire;
    }
    if let Some(role) = self.corner(u, y, v) {
      return role;
    }
    if y > self.corbel {
      return self.corbels(u, y, v);
    }
    let opening = self.panel(u, y, v).or_else(|| self.window(u, y, v));
    if let Some(role) = opening {
      return role;
    }
    if outline(u, v, stage) {
      // The blind porches of the three sides that have no door.
      let faces = a == body && v < body && y < self.edges[0];
      if faces && h >= 1 && arch_open(b, h - 1, 2, 5) {
        return if b == 0 && h == 1 { R::Fire } else { R::Air };
      }
      return R::Brick;
    }
    if self.is_line(y) || self.edges.contains(&y) {
      // A string course runs round all that stands out.
      let course = swelled(u, v, stage);
      return if course { R::Paving } else { R::Air };
    }
    if h <= PLINTH && b > 2 && a < EDGE && swelled(u, v, stage) {
      // The plinth, which covers no mark of the plaza.
      return if h < PLINTH { R::Brick } else { trim(u, v, false) };
    }
    if stage > 0
      && y == self.edges[stage - 1] + 1
      && outline(u, v, stage - 1)
    {
      return trim(u, v, false);
    }
    R::Air
  }

  /// The ring to which the foot's corners reach in the layer `y`, or 0 over
  /// them. Over each step they fall back by one ring a row.
  fn foot_ring(&self, y: i32) -> i32 {
    let ring = FOOT
      .iter()
      .zip(&self.foot)
      .map(|(&ring, &last)| ring - (y - last).max(0))
      .max()
      .expect("the foot has steps");
    if ring > BODY[0] {
      ring
    } else {
      0
    }
  }

  /// The cell of the foot's corners, or `None` where they have none. Each of
  /// the three steps ends in a band with a weathering over it. The middle
  /// one has a slit with a lamp, and on the lowest stands a brazier.
  fn corner(&self, u: i32, y: i32, v: i32) -> Option<StrongholdRole> {
    use StrongholdRole as R;
    let (a, b) = folded(u, v);
    if b < BODY[0] {
      return None;
    }
    let [low, middle, high] = self.foot;
    let ring = self.foot_ring(y);
    if a <= ring {
      let slit = b == SLIT && (low + 3..=middle - 2).contains(&y);
      return Some(if y == low && a == FOOT[0] {
        R::Paving
      } else if slit && a == FOOT[1] {
        R::Air
      } else if slit && a == FOOT[1] - 1 && y == low + 3 {
        R::Lamp
      } else {
        R::Brick
      });
    }
    let band = (y == middle || y == high) && a == ring + 1;
    if band && a <= FOOT[0] {
      return Some(R::Paving);
    }
    if a == FOOT[0] && b == a && y == low + 1 {
      return Some(R::Brick);
    }
    if a == FOOT[0] && b == a && y == low + 2 {
      return Some(R::Fire);
    }
    let weathering = y > self.g
      && a <= self.foot_ring(y - 1)
      && !outline(u, v, self.stage(y));
    weathering.then(|| trim(u, v, false))
  }

  /// The cell of a panel in the outer face of an arm, or `None` beside it: a
  /// recess one cell deep from string course to string course, with a lamp
  /// at its foot, so that the corners show at night.
  fn panel(&self, u: i32, y: i32, v: i32) -> Option<StrongholdRole> {
    let (a, b) = folded(u, v);
    let stage = self.stage(y);
    let (body, arm) = (BODY[stage], ARMS[stage]);
    let middle = b >= ARM_IN && (2 * b - ARM_IN - body).abs() <= 1;
    if !middle || a < arm - 1 || a > arm || self.edges.contains(&y) {
      return None;
    }
    let (low, high) = if y <= self.first {
      (self.g + PLINTH, self.first)
    } else {
      let line = self.line_over(y);
      (line - BAY, line)
    };
    let (up, left) = (y - low, high - y);
    if up < 2 || left < 2 {
      None
    } else if a < arm {
      (up == 2).then_some(StrongholdRole::Lamp)
    } else if left == 2 {
      Some(trim(u, v, true))
    } else {
      Some(StrongholdRole::Air)
    }
  }

  /// The cell of a niche, in the wall behind a strip: it breaks the face of
  /// the wall inside, and holds the lamps of the stair. Where the stair goes
  /// by, the niche has a ledge, or a walker would fall down it.
  fn niche(&self, u: i32, y: i32, v: i32) -> StrongholdRole {
    let ring = folded(u, v).0;
    let back = BODY[self.stage(y)].min(WALL + 1);
    if ring == back && (y - self.g) % LAMP_EVERY == 1 {
      return StrongholdRole::Lamp;
    }
    let near = WALL - 1;
    let beside = self.inside(u.clamp(-near, near), y, v.clamp(-near, near));
    if ring == WALL && beside == StrongholdRole::Air {
      StrongholdRole::Air
    } else {
      StrongholdRole::Brick
    }
  }

  /// The cell of a window with its frame, or `None` where there is none. The
  /// window is three wide: a mullion of lamps between two gratings, at the
  /// inner face of the wall. Under the crown a slit of lamps stands on each
  /// side of it.
  fn window(&self, u: i32, y: i32, v: i32) -> Option<StrongholdRole> {
    use StrongholdRole as R;
    let (a, b) = folded(u, v);
    let under = self.corbel - y;
    let belfry = BELFRY * BAY;
    let tall =
      under < belfry && self.corbel - belfry >= self.g + TALL_FROM;
    let bay = if tall { belfry } else { BAY };
    // The rows over the string course under the window, and the last row of
    // its frame.
    let (j, last) = (bay - under % bay, bay - 3);
    if j < 2 || j > last || y - j < self.g + PORCH_ROWS {
      return None;
    }
    let body = BODY[self.stage(y)];
    if b <= 1 && j >= 3 && j < last && a <= body {
      let shoulder = b == 1 && j >= last - 1;
      return Some(if shoulder {
        R::Brick
      } else if a > WALL {
        R::Air
      } else if b == 0 {
        R::Lamp
      } else {
        R::Grate
      });
    }
    if b <= 2 && a == body + 1 {
      if j == 2 || j == last {
        return Some(trim(u, v, j == 2));
      }
      if b == 2 {
        return Some(R::Brick);
      }
    }
    if tall && b == 6 && j >= 4 && j < last - 1 && a <= body {
      return Some(if a == WALL { R::Lamp } else { R::Air });
    }
    None
  }

  /// The cell of the corbels: a bracket at every fourth cell and at the
  /// corners, one ring farther out in each row, a cove between them under
  /// the deck, and lamps in the wall that light them from below.
  fn corbels(&self, u: i32, y: i32, v: i32) -> StrongholdRole {
    let (a, b) = folded(u, v);
    let (stage, left) = (self.stage(y), self.deck - y);
    let lit = (b == 2 || b == 6) && (left == 4 || left == 5);
    if lit && a == BODY[stage] {
      return StrongholdRole::Lamp;
    }
    if outline(u, v, stage) {
      return StrongholdRole::Brick;
    }
    let reach = EDGE + 1 - left;
    let cove = if left <= 2 { reach - left } else { 0 };
    let bracket = b % 4 == 0 || b == ARM_IN + 1 || a - b <= 1;
    let end = if a <= cove {
      cove
    } else if bracket && a <= reach {
      reach
    } else {
      return StrongholdRole::Air;
    };
    if a == end {
      trim(u, v, true)
    } else {
      StrongholdRole::Brick
    }
  }
}

/// The ring of the cell `(u, v)` and how far it lies from the middle of its
/// side: the tower is the same on its four sides and in both halves of
/// each, but for the door, the porch and the stair.
pub(crate) fn folded(u: i32, v: i32) -> (i32, i32) {
  let (a, b) = (u.abs(), v.abs());
  (a.max(b), a.min(b))
}

/// The side of the cell `(u, v)` that looks toward the axis.
fn inward(u: i32, v: i32) -> Direction {
  if v.abs() >= u.abs() {
    if v > 0 {
      Direction::North
    } else {
      Direction::South
    }
  } else if u > 0 {
    Direction::West
  } else {
    Direction::East
  }
}

/// A stair block as trim whose high side is toward the axis: a weathering,
/// or upside down with `hanging` a corbel.
pub(crate) fn trim(u: i32, v: i32, hanging: bool) -> StrongholdRole {
  StrongholdRole::Trim {
    facing: inward(u, v),
    hanging,
  }
}

/// Whether the wall of `stage`, with the arms of its corners and its
/// strips, holds the cell `(u, v)`.
fn outline(u: i32, v: i32, stage: usize) -> bool {
  let (a, b) = folded(u, v);
  let body = BODY[stage];
  let arm = b >= ARM_IN && b <= body && a <= ARMS[stage];
  let strip = b == STRIP && a <= STRIPS[stage];
  a >= WALL && (a <= body || arm || strip)
}

/// Whether the outline of `stage`, one cell wider on every side, holds the
/// cell `(u, v)`.
fn swelled(u: i32, v: i32, stage: usize) -> bool {
  folded(u, v).0 >= WALL
    && [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
      .iter()
      .any(|&(du, dv)| outline(u + du, v + dv, stage))
}

/// Whether a pointed arch is open `h` rows over its floor and `w` cells
/// from its middle: `half` is its width on each side of the middle and
/// `spring` the rows under the curve.
fn arch_open(w: i32, h: i32, half: i32, spring: i32) -> bool {
  let point = i32::from(w == 0);
  w <= half && h < spring + (half - w) * 3 / 2 + point
}

/// Whether the cell is open for the doorway in the south wall, 3 wide and 4
/// high (R529), or for the porch before it, which widens outward.
fn door_open(u: i32, h: i32, v: i32) -> bool {
  let w = u.abs();
  if v < WALL {
    false
  } else if v <= WALL + 1 {
    w <= 1 && h < 4
  } else {
    arch_open(w, h, (v - WALL - 1).min(3), 4)
  }
}

/// Whether the gabled masonry of the porch holds the cell.
fn in_porch(u: i32, h: i32, v: i32) -> bool {
  let w = u.abs();
  v > WALL && v <= 14 && w <= 5 && h <= 12 - (w * 3 + 1) / 2
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{GatehouseTower, REACH};
  use crate::stronghold_role::StrongholdRole;
  use crate::stronghold_site::StrongholdSite;
  use haiku_core::{BlockPos, DimensionHeights, Direction};

  /// The tower over a plaza at `g`, with its axis at (100, -40).
  fn tower(g: i32) -> GatehouseTower {
    GatehouseTower::of(&StrongholdSite::new(1, 0, (100, -40), g))
  }

  #[test]
  fn r627_the_zones_of_a_tower_on_a_low_plaza() {
    let t = tower(64);
    assert_eq!((t.lift, t.deck, t.corbel), (6, 297, 289));
    assert_eq!(t.edges, [109, 154, 199]);
    assert_eq!(t.flights, 22);
    let stages = [64, 109, 110, 155, 289].map(|y| t.stage(y));
    assert_eq!(stages, [0, 0, 1, 2, 3]);
  }

  #[test]
  fn r627_the_highest_plaza_has_a_crown_and_a_door() {
    let top = DimensionHeights::OVERWORLD.max_y();
    let t = tower(top - 24);
    assert_eq!((t.lift, t.deck, t.corbel), (0, 303, 300));
    assert_eq!(t.flights, 1);
  }

  #[test]
  #[should_panic(expected = "no tower fits")]
  fn r627_a_plaza_over_the_highest_one_is_refused() {
    tower(DimensionHeights::OVERWORLD.max_y() - 23);
  }

  #[test]
  fn r627_the_tower_has_a_say_in_its_box_only() {
    let t = tower(70);
    let b = t.bounds();
    assert_eq!(b.size(), [2 * REACH + 1, 250, 2 * REACH + 1]);
    for x in [b.lo[0], b.hi[0]] {
      for z in [b.lo[2], b.hi[2]] {
        for y in [b.lo[1], b.hi[1]] {
          let p = BlockPos::new(x, y, z);
          assert_eq!(t.role_at(p), Some(StrongholdRole::Air), "{p:?}");
        }
        assert_eq!(t.role_at(BlockPos::new(x, b.lo[1] - 1, z)), None);
        assert_eq!(t.role_at(BlockPos::new(x, b.hi[1] + 1, z)), None);
      }
    }
    for d in Direction::HORIZONTAL {
      let (dx, _, dz) = d.offset();
      let out = REACH + 1;
      let p = BlockPos::new(100 + dx * out, 80, -40 + dz * out);
      assert_eq!(t.role_at(p), None, "{p:?}");
    }
  }

  #[test]
  fn r627_the_decay_is_heavy_on_the_plaza_and_gone_higher_up() {
    let t = tower(64);
    assert_eq!(t.worn_at(64), 40);
    assert_eq!(t.worn_at(64 + 45), 20);
    assert_eq!(t.worn_at(64 + 90), 0);
    assert_eq!(t.worn_at(319), 0);
  }
}
