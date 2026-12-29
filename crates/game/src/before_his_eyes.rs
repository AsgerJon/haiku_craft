//! BeforeHisEyes: the end of the dragon when a hand has struck her
//! (docs/dragon_design.md, 8.2 and 24.1; R645, R701): where she comes to
//! lie before the eyes of the player, whether he sees her there, and when
//! she drags herself after him once.
//!
//! It is pure: it asks the land its two questions (`Land`) and knows
//! neither the world nor the session. How she goes there is the work of the
//! fight (`DragonFight::lie_before`), and so is the way that she ploughs
//! before.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DragonRecord, Vec3};
use haiku_mobs::{DragonFight, Foe, Land};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far before his eye the tip of her snout comes to lie, in blocks: so
/// near that her face fills two thirds of what he sees (R701; 2.2 before she
/// had grown).
const BEFORE: f64 = 2.6;

/// The ticks in which she comes there, and in which she drags herself after
/// him.
const COMES_IN: (u32, u32) = (26, 40);

/// The sides on which she lies down when something stands before him, in
/// degrees from his look: the nearest one that is free.
const SIDES: [f64; 7] = [0.0, 30.0, -30.0, 60.0, -60.0, 90.0, -90.0];

/// How far under his eye and how far over it the tip of her snout may lie
/// so that her body rests on the ground (APPROX, R645). On even ground it
/// lies 2.1 over his eye until she bows and smiles, for which she lays her
/// head down (R701).
const HEIGHTS: (f64, f64) = (1.5, 3.2);

/// Where the ground has to bear her, in blocks behind the tip of her snout:
/// her head, her breast and her hips (APPROX, R645). Her tail may hang over
/// an edge.
const RESTS: [f64; 3] =
  [0.0, DragonFight::SNOUT.0, DragonFight::SNOUT.0 + 9.75];

/// How much higher than under her breast the ground may be under her head
/// and her hips, in blocks (APPROX, R645).
const HUMP: f64 = 1.0;

/// How far beside her breast and over it he has to see, too, in blocks
/// (APPROX, R645, R701).
const BREAST: (f64, f64) = (3.5, 2.0);

/// He sees her when her head is so near to the middle of his look, in
/// degrees, and for so many ticks without a break.
const SEES: (f64, u32) = (30.0, 5);

/// So many ticks she waits for that at the most.
const WAITS: u32 = 100;

/// The ticks of waiting between which she drags herself after him. Later she
/// would not lie still before she smiles.
const FOLLOWS: (u32, u32) = (40, WAITS - COMES_IN.1);

/// He has walked off when he is farther from the tip of her snout, in
/// blocks.
const WALKS_OFF: f64 = 12.0;

// Every figure here is our own (APPROX, R645). Those that are not marked are
// in sections 8.2 and 12 of docs/dragon_design.md.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How she lies before him, and how long she has waited for his look.
/// Nothing of it is saved: after a load she comes to him anew.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct BeforeHisEyes {
  /// Where the tip of her snout lies, or will lie when she is there.
  snout: Option<Vec3>,
  /// The ticks until she lies there.
  comes: u32,
  /// Whether she has dragged herself after him. She does so once.
  followed: bool,
  /// For how many ticks without a break he has seen her.
  seen: u32,
  /// For how many ticks the clock of her end has waited for that.
  waited: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// `way`, which is level, turned to the right by `degrees`.
fn turned(way: Vec3, degrees: f64) -> Vec3 {
  let (sin, cos) = degrees.to_radians().sin_cos();
  Vec3::new(way.x * cos - way.z * sin, 0.0, way.x * sin + way.z * cos)
}

/// Where the tip of her snout lies when she lies along `way` before the eye
/// `eye`, whether nothing stands between him and her there, and whether the
/// ground bears her.
fn berth(eye: Vec3, way: Vec3, land: &Land<'_>) -> (Vec3, bool, bool) {
  let floor = |far: f64| {
    let cell = BlockPos::containing(eye + way * (BEFORE + far));
    (land.ground)(cell.x, cell.z).map(f64::from)
  };
  let (long, over) = DragonFight::SNOUT;
  // The height of the tip when her heart lies as high as it does on ground.
  let tip = DragonFight::LIES + over;
  let lies = floor(long).map(|y| y + tip);
  let (under, above) = HEIGHTS;
  let (low, high) = (eye.y - under, eye.y + above);
  let (y, bears) = match lies {
    Some(y) if y > high => (high, false),
    Some(y) if y >= low => {
      let most = y - tip + HUMP;
      let even = |far: f64| floor(far).is_some_and(|at| at <= most);
      (y, RESTS.into_iter().all(even))
    }
    // Over an edge, or he stands on something high: as high as his eye.
    _ => (eye.y, false),
  };
  let at = eye + way * BEFORE;
  let snout = Vec3::new(at.x, y, at.z);
  let heart = snout + way * long;
  let (wide, tall) = BREAST;
  let aside = turned(way, 90.0) * wide;
  let up = Vec3::new(0.0, tall, 0.0);
  let seen = [snout, heart, heart + aside, heart - aside, heart + up];
  let free = seen.into_iter().all(|at| (land.free)(eye, at));
  (snout, free, bears)
}

/// The place for the tip of her snout before the eye `eye` of one who looks
/// along `ahead`, which is level and 1 long, whatever his pitch is.
///
/// It is the nearest side to his look on which nothing stands and the ground
/// bears her. Is there none, as for one who looks out over an edge or stands
/// on a pillar, she lies in the air on the nearest side that is free.
fn place(eye: Vec3, ahead: Vec3, land: &Land<'_>) -> Vec3 {
  let berths = SIDES.map(|side| berth(eye, turned(ahead, side), land));
  let best = berths
    .iter()
    .find(|(_, free, bears)| *free && *bears)
    .or(berths.iter().find(|(_, free, _)| *free));
  best.unwrap_or(&berths[0]).0
}

/// Whether her head at `head` is before one who looks along `look`, which is
/// 1 long.
fn is_before(eye: Vec3, look: Vec3, head: Vec3) -> bool {
  let way = head - eye;
  way.dot(look) >= way.length() * SEES.0.to_radians().cos()
}

/// Whether he has gone from her, whose snout lies at `snout`, or has his
/// back to her.
fn has_left(eye: Vec3, ahead: Vec3, snout: Vec3) -> bool {
  let way = snout - eye;
  way.length() > WALKS_OFF || way.dot(ahead) < 0.0
}

impl BeforeHisEyes {
  /// One tick of her end by hand, after the fight has moved her: the clock
  /// of the act stands at `clock`, he looks along `ahead` when his pitch is
  /// left out, and her head is at `head`. Returns the place for the tip of
  /// her snout and the ticks in which she shall come there, when she has to
  /// set out.
  pub(crate) fn tick(
    &mut self,
    clock: u32,
    foe: &Foe,
    ahead: Vec3,
    head: Vec3,
    land: &Land<'_>,
  ) -> Option<(Vec3, u32)> {
    if clock < DragonRecord::TO_HIM {
      return None;
    }
    let (first, again) = COMES_IN;
    let Some(snout) = self.snout else {
      return Some(self.set_out(place(foe.eye, ahead, land), first));
    };
    let lies = self.comes == 0;
    self.comes = self.comes.saturating_sub(1);
    let sees = lies && is_before(foe.eye, foe.look, head);
    self.seen = if sees { self.seen.saturating_add(1) } else { 0 };
    if clock != DragonRecord::WAITS_AT {
      return None;
    }
    self.waited = self.waited.saturating_add(1);
    let (from, until) = FOLLOWS;
    let due = (from..=until).contains(&self.waited) && !self.followed;
    if !due || !has_left(foe.eye, ahead, snout) {
      return None;
    }
    self.followed = true;
    Some(self.set_out(place(foe.eye, ahead, land), again))
  }

  /// Whether the clock of her end may go on: he has seen her, or she has
  /// waited long enough.
  pub(crate) fn sees_her(&self) -> bool {
    self.seen >= SEES.1 || self.waited >= WAITS
  }

  /// She sets out for `snout` and is there in `ticks`.
  fn set_out(&mut self, snout: Vec3, ticks: u32) -> (Vec3, u32) {
    self.snout = Some(snout);
    self.comes = ticks;
    self.seen = 0;
    (snout, ticks)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Aabb;

  use super::*;

  /// The eye of one who stands at x 0.5 and z 0.5 with his feet at 200, and
  /// the way north, along which he looks.
  const EYE: Vec3 = Vec3::new(0.5, 201.62, 0.5);

  /// See `EYE`.
  const NORTH: Vec3 = Vec3::new(0.0, 0.0, -1.0);

  /// The place for her when `ground` is the land and `walls` stand on it.
  fn found(
    ground: impl Fn(i32, i32) -> Option<i32>,
    walls: &[Aabb],
  ) -> Vec3 {
    let free = |from: Vec3, to: Vec3| {
      walls.iter().all(|wall| wall.ray(from, to).is_none())
    };
    let land = Land {
      free: &free,
      ground: &ground,
    };
    place(EYE, NORTH, &land)
  }

  /// The degrees to the right of north in which the place `at` lies.
  fn side(at: Vec3) -> f64 {
    (at.x - EYE.x).atan2(EYE.z - at.z).to_degrees()
  }

  /// A wall of one block's thickness round the point `at`.
  fn wall(at: Vec3) -> Aabb {
    let half = Vec3::new(0.5, 3.0, 0.5);
    Aabb::new(at - half, at + half)
  }

  #[test]
  fn r645_on_flat_ground_she_lies_right_before_him() {
    let at = found(|_, _| Some(200), &[]);
    // Her heart is 3 blocks over the ground, the tip of her snout a little
    // more.
    assert!((at.y - 203.7225).abs() < 1e-9, "{at:?}");
    assert!((at.z - (0.5 - 2.6)).abs() < 1e-9 && at.x == 0.5, "{at:?}");
  }

  #[test]
  fn r645_on_uneven_ground_she_lies_as_the_ground_does() {
    // It falls by a block before him, and rises by two.
    let down = found(|_, z| Some(if z < -20 { 199 } else { 200 }), &[]);
    assert!((down.y - 202.7225).abs() < 1e-9, "{down:?}");
    assert!(side(down).abs() < 1e-9);
    // Two blocks under her hips are too much: she would lie in the hill. To
    // the side the ground is even.
    let up = found(|_, z| Some(if z < -28 { 202 } else { 200 }), &[]);
    assert!((side(up).abs() - 60.0).abs() < 1e-6, "{up:?}");
    // A hill all round him, as at the bottom of a pit: before him, and as
    // high as her neck bends.
    let pit = found(|_, _| Some(204), &[]);
    assert!((pit.y - 204.82).abs() < 1e-9 && side(pit).abs() < 1e-9);
  }

  #[test]
  fn r645_a_wall_in_the_way_sends_her_to_the_nearest_free_side() {
    let flat = |_: i32, _: i32| Some(200);
    let ahead = wall(EYE + NORTH * 6.0);
    let at = found(flat, &[ahead]);
    assert!((side(at) - 30.0).abs() < 1e-6, "{at:?}");
    let right = wall(EYE + turned(NORTH, 30.0) * 5.0);
    let at = found(flat, &[ahead, right]);
    assert!((side(at) + 30.0).abs() < 1e-6, "{at:?}");
    let left = wall(EYE + turned(NORTH, -30.0) * 5.0);
    let at = found(flat, &[ahead, right, left]);
    assert!((side(at) - 60.0).abs() < 1e-6, "{at:?}");
    // In a cell of his own she comes right before him all the same.
    let cell = Aabb::new(
      Vec3::new(-1.0, 199.0, -1.0),
      Vec3::new(2.0, 204.0, 2.0),
    );
    let at = found(flat, &[cell]);
    assert!(side(at).abs() < 1e-9, "{at:?}");
  }

  #[test]
  fn r645_at_an_edge_she_lies_on_the_land_and_else_in_the_air() {
    // The land ends 4 blocks north of him: she lies along the edge.
    let edge = |_: i32, z: i32| (z >= -4).then_some(200);
    let at = found(edge, &[]);
    assert!((side(at) - 90.0).abs() < 1e-6, "{at:?}");
    assert!((at.y - 203.7225).abs() < 1e-9);
    // He stands on a pillar in the void: before his eyes and as high.
    let pillar = |x: i32, z: i32| (x == 0 && z == 0).then_some(200);
    let at = found(pillar, &[]);
    assert!(side(at).abs() < 1e-9 && at.y == EYE.y, "{at:?}");
  }

  /// One who stands there and looks along `look`.
  fn foe(eye: Vec3, look: Vec3) -> Foe {
    let feet = eye - Vec3::new(0.0, 1.62, 0.0);
    Foe {
      before: feet,
      feet,
      eye,
      look,
      reach: 3.0,
      inside: None,
      swings: false,
      blocked_at: None,
      peaceful: false,
    }
  }

  /// Runs her end from 44 on with `him`, who is asked in each tick for his
  /// eye and his level look, and gives the tick in which it was over, and
  /// the ticks in which she set out, each with the place of her snout.
  fn run(him: impl Fn(u32) -> (Vec3, Vec3)) -> (u32, Vec<(u32, Vec3)>) {
    let free = |_: Vec3, _: Vec3| true;
    let ground = |_: i32, _: i32| Some(200);
    let land = Land {
      free: &free,
      ground: &ground,
    };
    let mut lies = BeforeHisEyes::default();
    let mut way = Vec::new();
    let mut clock = DragonRecord::TO_HIM - 2;
    for tick in 0..1_000 {
      let waits = clock == DragonRecord::WAITS_AT && !lies.sees_her();
      clock += u32::from(!waits);
      if clock == DragonRecord::BY_HAND {
        return (tick, way);
      }
      let (eye, look) = him(tick);
      let head = way.last().map_or(EYE, |(_, snout)| *snout);
      let foe = foe(eye, look);
      let sets_out = lies.tick(clock, &foe, look, head, &land);
      if let Some((snout, ticks)) = sets_out {
        let want = if way.is_empty() { 26 } else { 40 };
        assert_eq!(ticks, want);
        way.push((tick, snout));
      }
    }
    panic!("she waits for ever: {way:?}");
  }

  #[test]
  fn r645_who_looks_at_her_lets_no_time_pass() {
    let (ticks, way) = run(|_| (EYE, NORTH));
    // From tick 42 of her end to 247.
    assert_eq!(ticks, 204);
    assert_eq!(way.len(), 1);
    assert_eq!(way[0].0, 1, "at 44");
  }

  #[test]
  fn r645_who_never_looks_is_waited_for_100_ticks() {
    // He looks aside, but neither goes nor turns his back to her.
    let aside = turned(NORTH, 80.0);
    let him = |tick: u32| (EYE, if tick < 2 { NORTH } else { aside });
    let (ticks, way) = run(him);
    assert_eq!(ticks, 204 + 99);
    assert_eq!(way.len(), 1, "she lies still");
  }

  #[test]
  fn r645_who_walks_off_is_followed_once() {
    // He turns his back to her for good. She drags herself round him, and he
    // sees her.
    let him = |tick: u32| (EYE, if tick < 2 { NORTH } else { -NORTH });
    let (ticks, way) = run(him);
    assert_eq!(way.len(), 2);
    // 186 is the tick 143, in which she begins to wait.
    assert_eq!(way[1].0, 143 + 39);
    assert!((way[1].1.z - (EYE.z + 2.6)).abs() < 1e-9, "before him");
    assert_eq!(ticks, 204 + 39 + 40 + 5);
    // One who spins away from her again and again is not followed again.
    let spins = |tick: u32| {
      let far = if tick < 2 { 0.0 } else { f64::from(tick) * 170.0 };
      (EYE, turned(NORTH, far))
    };
    let (ticks, way) = run(spins);
    assert!(way.len() <= 2, "{way:?}");
    assert_eq!(ticks, 204 + 99);
    // Nor is he who walks off when it is nearly over.
    let late = |tick: u32| {
      let aside = turned(NORTH, 80.0);
      let gone = if tick < 143 + 70 { 0.0 } else { 20.0 };
      let look = if tick < 2 { NORTH } else { aside };
      (EYE + Vec3::new(gone, 0.0, 0.0), look)
    };
    let (ticks, way) = run(late);
    assert_eq!((ticks, way.len()), (204 + 99, 1));
  }

  #[test]
  fn r645_twelve_blocks_are_not_far_and_thirteen_are() {
    let snout = EYE + NORTH * 2.2;
    let back = |far: f64| EYE - NORTH * far;
    assert!(!has_left(back(9.7), NORTH, snout));
    assert!(has_left(back(9.9), NORTH, snout));
    assert!(has_left(EYE, -NORTH, snout));
    let head = EYE + NORTH * 4.0;
    for (degrees, sees) in [(0.0, true), (29.9, true), (30.1, false)] {
      let look = turned(NORTH, degrees);
      assert_eq!(is_before(EYE, look, head), sees, "{degrees}");
    }
  }
}
