//! ShipRoute: the way of a great End ship from her pier to the quay of the
//! harbour, or from the harbour out (R642), and the lamps beside it
//! (docs/end_ship_design.md, 7.5; R604).
//!
//! The owner asked for a ship that sails "towards a pre planned route". The
//! way is a function of the seed and of the ship alone. It says for every
//! tick how far she has gone from her mooring: exactly nothing at the
//! start, exactly the blocks to the quay at the end. She keeps her heading
//! and slides across, so one curve over the blocks ahead describes her:
//!
//! 1. across: straight, a long bend, straight;
//! 2. the length of that curve, so that her speed along it is even;
//! 3. the speed: rest, 30 seconds of gain, an even run, 30 of loss, rest;
//! 4. the height: low, but clear of every island and of every other ship;
//! 5. the leaving and the arriving: up, and aside from the pier.
//!
//! All figures are our own (APPROX, R604). Two of them differ from the
//! design, whose limits its own figures did not keep in a trial of 2,678
//! ships: the bend is of the fifth degree and a little longer, since that
//! of the third turned short ways too hard, and the climb is limited, since
//! half of all ways lead over another moored ship.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_core::{BlockPos, ChunkPos, ChunkRect, Direction, Vec3};

use crate::cell_box::CellBox;
use crate::end_ground::islands_within;
use crate::end_ship::EndShip;
use crate::great_ship::GreatShip;
use crate::harbour::Harbour;
use crate::road_stone::RoadStone;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The blocks ahead from one entry of the tables to the next.
const STEP: f64 = 16.0;

/// The least blocks ahead that a way has: rule 2 of the sites (section 7.4
/// of the design).
const LEAST_AHEAD: f64 = 1_000.0;

/// The blocks ahead that run straight before the bend and after it, so that
/// she is clear of both islands before she turns (APPROX, R604).
const STRAIGHT: (f64, f64) = (100.0, 250.0);

/// The greatest speed, in blocks a tick: 30 blocks a second (APPROX, R604).
const TOP_SPEED: f64 = 1.5;

/// The ticks at rest at both ends of the way (APPROX, R604).
const REST: f64 = 100.0;

/// The ticks in which she gains her speed, and those in which she loses it
/// (APPROX, R604).
const RAMP: f64 = 600.0;

/// The steps of Newton's method from the table to the exact place.
const NEWTON_STEPS: usize = 4;

/// The blocks that the ship of the harbour sails, straight ahead (APPROX,
/// R642; docs/dragon_design.md, 9.3). Of the 2,400 ticks that this takes a
/// player aboard is awake for 1,150: 57 seconds of open sky.
const OUTWARD: i32 = 2_400;

/// How far the deck rises over the straight line from pier to pier, in
/// blocks (APPROX, R604).
const LIFT: f64 = 6.0;

/// How far the deck lies above the top layer of what is under the hull:
/// the keel, 20 layers lower, passes it by 8 (APPROX, R604).
const CLEARANCE: i32 = 28;

/// The blocks that the hull reaches behind the mooring and ahead of it.
const HULL_AHEAD: (i32, i32) = (36, 123);

/// The blocks from the mooring to the two sides of the hull, to starboard,
/// with a block to spare and with the slide from the pier.
const HULL_ASIDE: (i32, i32) = (43, 86);

/// How near a thing may come to her side before she rises over it, in
/// blocks (APPROX, R604).
const GAP: i32 = 8;

/// The entries of the height table on each side over which the greatest
/// height is taken.
const PLATEAU: usize = 15;

/// The half width of the triangle of weights that smooths the heights, in
/// entries. It is less than `PLATEAU`, so no height falls below its need.
const BLUR: usize = 13;

/// The steepest climb, in blocks up for a block ahead: at full speed 0.45
/// a tick (APPROX, R604).
const CLIMB: f64 = 0.3;

/// The ticks in which she rises from her pier, and those in which she comes
/// down to the quay (APPROX, R604).
const RISE: f64 = 400.0;

/// How far she slides from the pier before she goes ahead, in blocks, and
/// in how many ticks (APPROX, R604).
const SLIDE: (f64, f64) = (9.0, 160.0);

/// The layers of the End, for a box of whole columns.
const LAYERS: (i32, i32) = (0, 255);

/// The width of a group of great ships in blocks, as their ids count
/// (`GreatShip::id`).
const GROUP_WIDTH: i32 = 960;

/// The first stones of the road, which are seen from her bridge while she
/// is moored: the first and the last of them, in blocks ahead of the
/// mooring, and the blocks between two (APPROX, R604).
const NEAR_STONES: (i32, i32, usize) = (160, 448, 48);

/// The stones after those: the first, and the blocks between two (APPROX,
/// R604).
const FAR_STONES: (i32, usize) = (544, 96);

/// The last blocks of the way, which have no stones (APPROX, R604).
const BARE_END: f64 = 400.0;

/// The blocks of the way over which she lies beside a stone: from so many
/// before it to so many after it.
const BESIDE: (f64, f64) = (130.0, 40.0);

/// Where the lamp of a stone to port and that of one to starboard stand,
/// in blocks to starboard of the mooring as she passes: 25 beside the hull
/// (APPROX, R604).
const STONE_ASIDE: (i32, i32) = (19, 101);

/// The blocks from the mooring ahead to the bridge, and the layers from the
/// deck up to its windows.
const BRIDGE: (f64, f64) = (96.0, 14.0);

/// The blocks from a stone to the place of the mooring when that stone lies
/// 120 blocks behind the stern.
const PASSED: f64 = 156.0;

/// How near the hull of another moored ship a stone may stand, in blocks:
/// her ward ends there (APPROX, R604).
const WARD: i32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The great ships of the groups that were asked for; `None` for a group
/// without one, and for that of the ship that sails.
type Moored = HashMap<ChunkPos, Option<GreatShip>>;

/// The way of one ship, with its stones (R604).
///
/// It is built once and kept: no answer depends on when it is asked for.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipRoute {
  /// The land cell in which a walker stands where her pier begins.
  mooring: BlockPos,
  /// The way her bow points from the pier to the quay.
  heading: Direction,
  /// The way from the mooring to the quay, in whole blocks.
  end: BlockPos,
  /// The part of it along the heading, in blocks.
  ahead: f64,
  /// The part of it to starboard, in blocks.
  aside: f64,
  /// The ticks from the pier to the quay.
  ticks: u32,
  /// Her speed between gaining and losing it, in blocks a tick.
  speed: f64,
  /// The length of the curve up to every 16th block ahead, and up to the
  /// last one.
  lengths: Vec<f64>,
  /// The layers of the deck floor over every 16th block ahead, from which
  /// `height_over` draws a smooth line.
  heights: Vec<f64>,
  /// The stones, in the order in which she passes them.
  stones: Vec<RoadStone>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The curve from 0 to 1 that begins and ends level.
fn eased(part: f64) -> f64 {
  let t = part.clamp(0.0, 1.0);
  t * t * (3.0 - 2.0 * t)
}

/// The curve from 0 to 1 that begins and ends level and straight.
fn bent(part: f64) -> f64 {
  let t = part.clamp(0.0, 1.0);
  t * t * t * (t * (6.0 * t - 15.0) + 10.0)
}

/// The slope of `bent`.
fn bent_slope(part: f64) -> f64 {
  let t = part.clamp(0.0, 1.0);
  let level = t * (1.0 - t);
  30.0 * level * level
}

/// The heights of the line of the deck, from the least height that each
/// entry needs.
///
/// Each entry takes the greatest need within `PLATEAU` entries, or what the
/// steepest climb to a higher one asks for, and then the mean of those
/// within `BLUR`, which is never below the needs next to it.
fn smoothed(least: &[f64]) -> Vec<f64> {
  let last = least.len() - 1;
  let mut high: Vec<f64> = (0..=last)
    .map(|i| {
      let from = i.saturating_sub(PLATEAU);
      let to = (i + PLATEAU).min(last);
      least[from..=to].iter().copied().fold(f64::MIN, f64::max)
    })
    .collect();
  let step = CLIMB * STEP;
  for i in 1..=last {
    high[i] = high[i].max(high[i - 1] - step);
  }
  for i in (0..last).rev() {
    high[i] = high[i].max(high[i + 1] - step);
  }
  (0..=last)
    .map(|i| {
      let mut sum = 0.0;
      let mut weights = 0.0;
      for j in 0..2 * BLUR - 1 {
        // The entry `j + 1 - BLUR` further on; the ends go on level.
        let at = (i + j).saturating_sub(BLUR - 1).min(last);
        let weight = (BLUR - j.abs_diff(BLUR - 1)) as f64;
        sum += weight * high[at];
        weights += weight;
      }
      sum / weights
    })
    .collect()
}

/// The hulls of the moored ships that share a cell with `area`.
fn hulls_in(
  seed: i64,
  harbour: &Harbour,
  moored: &mut Moored,
  area: &CellBox,
) -> Vec<CellBox> {
  let group = |v: i32| v.div_euclid(GROUP_WIDTH);
  let groups = ChunkRect {
    lo: ChunkPos::new(group(area.lo[0]), group(area.lo[2])),
    hi: ChunkPos::new(group(area.hi[0]), group(area.hi[2])),
  };
  let mut out = Vec::new();
  for id in groups.positions() {
    let ship = moored
      .entry(id)
      .or_insert_with(|| GreatShip::in_group(seed, harbour, id));
    let hull = ship.map(|ship| ship.hull_at_pier());
    out.extend(hull.filter(|hull| hull.intersects(area)));
  }
  out
}

impl ShipRoute {
  /// How many ticks before the end of the way a player aboard falls asleep
  /// at the latest (APPROX, R604).
  ///
  /// The sleep takes 260 ticks. With 1,250 the bridge is still at least 480
  /// blocks from the island of the harbour when his picture is black, so he
  /// has not seen it come near. The design has 1,100, with which a few ways
  /// in a hundred came nearer than that, since they bend at their end.
  pub const SLEEP_BEFORE_END: u32 = 1_250;

  /// The way of `ship` to `harbour` in the world with `seed`.
  ///
  /// # Panics
  ///
  /// When the quay lies less than `LEAST_AHEAD` blocks ahead of her, which
  /// the rules of her site rule out.
  pub(crate) fn of(
    seed: i64,
    harbour: &Harbour,
    ship: &GreatShip,
  ) -> ShipRoute {
    let mooring = ship.mooring();
    let end = harbour
      .quay(ship.heading())
      .add(-mooring.x, -mooring.y, -mooring.z);
    ShipRoute::over(seed, harbour, ship, end)
  }

  /// The way out of the ship that lies at the harbour: `OUTWARD` blocks
  /// straight ahead, over whatever lies there (R642). She has no quay to
  /// come to. Who is aboard falls asleep on the way, and she is back at hers
  /// when he has left the End.
  pub(crate) fn outward(
    seed: i64,
    harbour: &Harbour,
    ship: &GreatShip,
  ) -> ShipRoute {
    let (dx, _, dz) = ship.heading().offset();
    let end = BlockPos::new(dx * OUTWARD, 0, dz * OUTWARD);
    ShipRoute::over(seed, harbour, ship, end)
  }

  /// The way of `ship` that ends `end` blocks from her mooring.
  ///
  /// # Panics
  ///
  /// When that is less than `LEAST_AHEAD` blocks ahead of her.
  fn over(
    seed: i64,
    harbour: &Harbour,
    ship: &GreatShip,
    end: BlockPos,
  ) -> ShipRoute {
    let (mooring, heading) = (ship.mooring(), ship.heading());
    let (dx, _, dz) = heading.offset();
    let (sx, _, sz) = heading.rotate_cw().offset();
    let ahead = f64::from(dx * end.x + dz * end.z);
    assert!(
      ahead >= LEAST_AHEAD,
      "her way ends only {ahead} blocks ahead of {ship:?}"
    );
    let mut route = ShipRoute {
      mooring,
      heading,
      end,
      ahead,
      aside: f64::from(sx * end.x + sz * end.z),
      ticks: 0,
      speed: 0.0,
      lengths: Vec::new(),
      heights: Vec::new(),
      stones: Vec::new(),
    };
    route.measure();
    // She is not in her own way.
    let mut moored = Moored::from([(ship.id(), None)]);
    route.heights = route.heights_over(seed, harbour, &mut moored);
    route.stones = route.stones_beside(seed, harbour, &mut moored);
    route
  }

  /// The ticks from the moment the mooring lets go to that at which she
  /// lies at the quay.
  pub fn ticks(&self) -> u32 {
    self.ticks
  }

  /// The way from the mooring to the quay, in whole blocks.
  pub fn end(&self) -> BlockPos {
    self.end
  }

  /// The stones beside the way, in the order in which she passes them.
  pub fn stones(&self) -> &[RoadStone] {
    &self.stones
  }

  /// How far she is from her mooring at `time`, in ticks: exactly nothing
  /// at 0 and before, exactly `end` at `ticks` and after.
  pub fn at(&self, time: f64) -> Vec3 {
    if time <= 0.0 {
      return Vec3::ZERO;
    }
    if time >= f64::from(self.ticks) {
      let BlockPos { x, y, z } = self.end;
      return Vec3::new(f64::from(x), f64::from(y), f64::from(z));
    }
    let [ahead, aside, deck] = self.place(time);
    let (dx, _, dz) = self.heading.offset();
    let (sx, _, sz) = self.heading.rotate_cw().offset();
    Vec3::new(
      f64::from(dx) * ahead + f64::from(sx) * aside,
      deck - self.decks().0,
      f64::from(dz) * ahead + f64::from(sz) * aside,
    )
  }

  /// Fills the table of the lengths, and from it the ticks of the way and
  /// the speed. The speed is a hair below the greatest one, so that whole
  /// ticks bring her exactly to the quay.
  fn measure(&mut self) {
    let mut length = 0.0;
    let mut from = 0.0;
    self.lengths.push(length);
    while from < self.ahead {
      let to = (from + STEP).min(self.ahead);
      length += self.stretch(from, to);
      self.lengths.push(length);
      from = to;
    }
    // Gaining and losing speed take the time of twice their way.
    let full = (length / TOP_SPEED).ceil();
    self.speed = length / full;
    self.ticks = (full + RAMP + 2.0 * REST) as u32;
  }

  /// The least heights over every 16th block ahead, smoothed: the line from
  /// pier to pier with its lift, and the height that clears what lies under
  /// the hull.
  fn heights_over(
    &self,
    seed: i64,
    harbour: &Harbour,
    moored: &mut Moored,
  ) -> Vec<f64> {
    let last = (self.ahead / STEP).ceil() as i32;
    let (from, to) = self.decks();
    let least: Vec<f64> = (0..=last)
      .map(|k| {
        let line = from + (to - from) * self.share(f64::from(k) * STEP);
        let under = self.under_hull(k, last);
        let mut tops: Vec<i32> = islands_within(seed, &under, GAP)
          .iter()
          .map(|island| island.top)
          .collect();
        let near = under.expand(GAP);
        let small = EndShip::touching(seed, &near);
        tops.extend(small.iter().map(|ship| ship.bounds().hi[1]));
        let hulls = hulls_in(seed, harbour, moored, &near);
        tops.extend(hulls.iter().map(|hull| hull.hi[1]));
        tops.into_iter().fold(line + LIFT, |height, top| {
          height.max(f64::from(top + CLEARANCE))
        })
      })
      .collect();
    smoothed(&least)
  }

  /// The columns that the hull may cover while the mooring lies between the
  /// entries before and after `k`, of which `last` is the last one.
  fn under_hull(&self, k: i32, last: i32) -> CellBox {
    let step = STEP as i32;
    let from = step * (k - 1).max(0);
    let to = step * (k + 1).min(last);
    let middle = step * k;
    let across =
      [from, middle, to].map(|ahead| self.across(f64::from(ahead)));
    let least = across.into_iter().fold(f64::MAX, f64::min).floor();
    let most = across.into_iter().fold(f64::MIN, f64::max).ceil();
    self.columns(
      (from - HULL_AHEAD.0, to + HULL_AHEAD.1),
      (least as i32 + HULL_ASIDE.0, most as i32 + HULL_ASIDE.1),
    )
  }

  /// The box of whole columns between two places ahead of the mooring and
  /// two to starboard of it.
  fn columns(&self, ahead: (i32, i32), aside: (i32, i32)) -> CellBox {
    let a = self.column(ahead.0, aside.0);
    let b = self.column(ahead.1, aside.1);
    CellBox::new(
      [a.x.min(b.x), LAYERS.0, a.z.min(b.z)],
      [a.x.max(b.x), LAYERS.1, a.z.max(b.z)],
    )
  }

  /// The land cell so many blocks ahead of the mooring and to starboard.
  fn column(&self, ahead: i32, aside: i32) -> BlockPos {
    let (dx, _, dz) = self.heading.offset();
    let (sx, _, sz) = self.heading.rotate_cw().offset();
    self.mooring.add(
      dx * ahead + sx * aside,
      0,
      dz * ahead + sz * aside,
    )
  }

  /// The stones beside the way: port, starboard, port and so on, without
  /// those that have no room.
  fn stones_beside(
    &self,
    seed: i64,
    harbour: &Harbour,
    moored: &mut Moored,
  ) -> Vec<RoadStone> {
    let near = (NEAR_STONES.0..=NEAR_STONES.1).step_by(NEAR_STONES.2);
    let end = (self.ahead - BARE_END) as i32;
    let far = (FAR_STONES.0..=end).step_by(FAR_STONES.1);
    near
      .chain(far)
      .enumerate()
      .map(|(i, ahead)| self.stone(ahead, i % 2 == 0))
      .filter(|stone| {
        let lamp = [stone.lamp.x, stone.lamp.y, stone.lamp.z];
        let round = stone.area().expand(WARD);
        islands_within(seed, &CellBox::new(lamp, lamp), 1).is_empty()
          && EndShip::touching(seed, &stone.area()).is_empty()
          && hulls_in(seed, harbour, moored, &round).is_empty()
      })
      .collect()
  }

  /// The stone so many blocks ahead of the mooring, to port or to
  /// starboard, on the layer of the windows of the bridge as she passes.
  fn stone(&self, ahead: i32, port: bool) -> RoadStone {
    let along = f64::from(ahead);
    // She goes across one way only, so the ends hold the least and the
    // most of it.
    let before = self.across(along - BESIDE.0);
    let after = self.across(along + BESIDE.1);
    let aside = if port {
      before.min(after).floor() as i32 + STONE_ASIDE.0
    } else {
      before.max(after).ceil() as i32 + STONE_ASIDE.1
    };
    let [_, _, deck] = self.place(self.time_over(along - BRIDGE.0));
    let column = self.column(ahead, aside);
    let layer = (deck + BRIDGE.1).round() as i32;
    RoadStone {
      lamp: BlockPos::new(column.x, layer, column.z),
      passed: self.time_over(along + PASSED).ceil() as u32,
    }
  }

  /// The layers of the two piers: those of their floors, which are that of
  /// her deck floor at rest.
  fn decks(&self) -> (f64, f64) {
    let from = self.mooring.y - 1;
    (f64::from(from), f64::from(from + self.end.y))
  }

  /// Where she is at `time` between the ends of the way: the blocks ahead
  /// of the mooring, those to starboard, and the layer of the deck floor.
  fn place(&self, time: f64) -> [f64; 3] {
    let left = f64::from(self.ticks) - time;
    let ahead = self.ahead_at(self.length_at(time));
    let slide = SLIDE.0 * eased(time / SLIDE.1) * eased(left / SLIDE.1);
    let (from, to) = self.decks();
    let deck = self.height_over(ahead);
    let deck = from + (deck - from) * eased(time / RISE);
    let deck = to + (deck - to) * eased(left / RISE);
    [ahead, self.across(ahead) + slide, deck]
  }

  /// The part of the bend that lies behind her `ahead` blocks from the
  /// mooring, from 0 to 1.
  fn share(&self, ahead: f64) -> f64 {
    bent((ahead - STRAIGHT.0) / self.bend())
  }

  /// The blocks ahead over which she bends her course.
  fn bend(&self) -> f64 {
    self.ahead - STRAIGHT.0 - STRAIGHT.1
  }

  /// The blocks to starboard of the mooring, `ahead` blocks from it.
  fn across(&self, ahead: f64) -> f64 {
    self.aside * self.share(ahead)
  }

  /// The length of the curve for one block ahead, at `ahead`.
  fn steepness(&self, ahead: f64) -> f64 {
    let part = (ahead - STRAIGHT.0) / self.bend();
    let slope = self.aside / self.bend() * bent_slope(part);
    (1.0 + slope * slope).sqrt()
  }

  /// The length of the curve between two places ahead, at most `STEP`
  /// apart: Simpson's rule over four parts.
  fn stretch(&self, from: f64, to: f64) -> f64 {
    let part = (to - from) / 4.0;
    let at = |i: f64| self.steepness(from + i * part);
    let odd = at(1.0) + at(3.0);
    part / 3.0 * (at(0.0) + 4.0 * odd + 2.0 * at(2.0) + at(4.0))
  }

  /// The place ahead of entry `k` of the lengths.
  fn knot(&self, k: usize) -> f64 {
    (k as f64 * STEP).min(self.ahead)
  }

  /// The length of the whole curve.
  fn length(&self) -> f64 {
    self.lengths[self.lengths.len() - 1]
  }

  /// The place ahead at which she has sailed `length` blocks along the
  /// curve. A straight line between two entries would show as a jerk, so
  /// Newton's method goes on from it.
  fn ahead_at(&self, length: f64) -> f64 {
    let last = self.lengths.len() - 2;
    let behind = self.lengths.partition_point(|&l| l <= length);
    let k = behind.saturating_sub(1).min(last);
    let (low, high) = (self.lengths[k], self.lengths[k + 1]);
    let (from, to) = (self.knot(k), self.knot(k + 1));
    let mut ahead = from + (length - low) / (high - low) * (to - from);
    for _ in 0..NEWTON_STEPS {
      let over = low + self.stretch(from, ahead) - length;
      ahead -= over / self.steepness(ahead);
    }
    ahead
  }

  /// The blocks along the curve that she has sailed at `time`.
  fn length_at(&self, time: f64) -> f64 {
    let gained = (time - REST).max(0.0);
    let left = (f64::from(self.ticks) - REST - time).max(0.0);
    if gained < RAMP {
      self.speed * gained * gained / (2.0 * RAMP)
    } else if left < RAMP {
      self.length() - self.speed * left * left / (2.0 * RAMP)
    } else {
      self.speed * (gained - RAMP / 2.0)
    }
  }

  /// The time at which she is `ahead` blocks from the mooring, along the
  /// heading: the other way round of `length_at` and `ahead_at`.
  fn time_over(&self, ahead: f64) -> f64 {
    let last = self.lengths.len() - 2;
    let k = ((ahead / STEP) as usize).min(last);
    let length = self.lengths[k] + self.stretch(self.knot(k), ahead);
    let left = self.length() - length;
    let ramp = self.speed * RAMP / 2.0;
    let slow = |way: f64| (2.0 * RAMP * way / self.speed).sqrt();
    if length < ramp {
      REST + slow(length)
    } else if left < ramp {
      f64::from(self.ticks) - REST - slow(left)
    } else {
      REST + RAMP / 2.0 + length / self.speed
    }
  }

  /// The layer of the deck floor, `ahead` blocks from the mooring, without
  /// the leaving and the arriving: a smooth curve between the entries of
  /// the heights, of which it takes the weighted mean of three.
  fn height_over(&self, ahead: f64) -> f64 {
    let last = self.heights.len() - 1;
    let place = ahead / STEP;
    let i = ((place + 0.5) as usize).min(last);
    let t = place - i as f64;
    let before = self.heights[i.saturating_sub(1)];
    let after = self.heights[(i + 1).min(last)];
    let (down, up) = (0.5 - t, 0.5 + t);
    down * down / 2.0 * before
      + (0.75 - t * t) * self.heights[i]
      + up * up / 2.0 * after
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;
  use haiku_core::DimensionId;

  use super::*;
  use crate::generator::Generator;

  /// The seed of the ways that are looked at one by one.
  const SEED: i64 = 7;

  /// The groups that touch the origin.
  const INNER: [(i32, i32); 4] = [(-1, -1), (0, -1), (-1, 0), (0, 0)];

  /// The ticks that the sleep of a player aboard takes.
  const SLEEP: u32 = 260;

  /// The latest tick of a way at which he begins to sleep.
  const AWAKE_AT_MOST: u32 = 4_540;

  /// Something that she has to pass.
  struct Thing {
    /// Its columns: the least x and z, then the greatest.
    columns: [f64; 4],
    /// How near the columns of the hull come without lying over it.
    reach: f64,
    /// Its top layer.
    top: f64,
    /// Whether it is an island, of which the sites keep clear.
    island: bool,
  }

  /// What one way was like.
  struct Trip {
    /// Its ticks.
    ticks: u32,
    /// Its length in blocks.
    length: f64,
    /// The most blocks up or down in a tick.
    climb: f64,
    /// Whether a small ship or a moored one was near in the first ticks.
    close: bool,
    /// The most ticks in a row without an island within 100 blocks.
    bare: u32,
    /// The most ticks in a row without an island or a stone.
    dark: u32,
  }

  /// The columns of a box.
  fn columns(area: &CellBox) -> [f64; 4] {
    [area.lo[0], area.lo[2], area.hi[0], area.hi[2]].map(f64::from)
  }

  /// The blocks between two boxes of columns, 0 where they meet.
  fn gap(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    let x = (a[0] - b[2]).max(b[0] - a[2]).max(0.0);
    let z = (a[1] - b[3]).max(b[1] - a[3]).max(0.0);
    (x * x + z * z).sqrt()
  }

  /// The island of the harbour, as columns.
  fn harbour_island(harbour: &Harbour) -> [f64; 4] {
    let BlockPos { x, z, .. } = harbour.centre();
    let half = Harbour::HALF;
    [x - half, z - half, x + half, z + half].map(f64::from)
  }

  /// All that lies round the way of `ship`: the islands, the small ships
  /// and the moored ones, each with 8 blocks round it, and the harbour,
  /// which she never nears by 40.
  fn things(
    seed: i64,
    harbour: &Harbour,
    ship: &GreatShip,
    moored: &mut Moored,
  ) -> Vec<Thing> {
    let (a, b) = (ship.mooring(), harbour.quay(ship.heading()));
    let round = CellBox::new(
      [a.x.min(b.x), 0, a.z.min(b.z)],
      [a.x.max(b.x), 255, a.z.max(b.z)],
    )
    .expand(300);
    let mut out = vec![Thing {
      columns: harbour_island(harbour),
      reach: 40.0,
      top: f64::INFINITY,
      island: true,
    }];
    for island in islands_within(seed, &round, 0) {
      let (x, z) = (island.centre_x, island.centre_z);
      out.push(Thing {
        columns: [x, z, x, z].map(f64::from),
        reach: f64::from(island.radius + 5 + 8),
        top: f64::from(island.top),
        island: true,
      });
    }
    let own = ship.hull_at_pier();
    let mut boxes = hulls_in(seed, harbour, moored, &round);
    boxes.retain(|hull| *hull != own);
    let small = EndShip::touching(seed, &round);
    boxes.extend(small.iter().map(|ship| ship.bounds()));
    for part in &boxes {
      out.push(Thing {
        columns: columns(part),
        reach: 8.0,
        top: f64::from(part.hi[1]),
        island: false,
      });
    }
    out
  }

  /// Sails the whole way of `ship`, tick by tick, and looks at each of them:
  /// the pace, the room under the keel, the stones, and the harbour in the
  /// last moment awake. `moored` keeps the ships of this seed.
  fn sail(
    seed: i64,
    harbour: &Harbour,
    ship: &GreatShip,
    moored: &mut Moored,
  ) -> Trip {
    let route = ShipRoute::of(seed, harbour, ship);
    let own = ship.hull_at_pier();
    let berth = columns(&own);
    let hull = |at: Vec3| {
      let [x0, z0, x1, z1] = berth;
      [x0 + at.x, z0 + at.z, x1 + at.x, z1 + at.z]
    };
    let places: Vec<Vec3> = (0..=route.ticks())
      .map(|tick| route.at(f64::from(tick)))
      .collect();
    // She goes less than 90 blocks in 60 ticks, so nothing is missed.
    let mut things = things(seed, harbour, ship, moored);
    things.retain(|thing| {
      let reach = thing.reach + 100.0 + 90.0;
      let mut some = places.iter().step_by(60);
      some.any(|&at| gap(&hull(at), &thing.columns) < reach)
    });
    let stones: Vec<[f64; 4]> =
      route.stones().iter().map(|s| columns(&s.area())).collect();
    let mut trip = Trip {
      ticks: route.ticks(),
      length: route.length(),
      climb: 0.0,
      close: false,
      bare: 0,
      dark: 0,
    };
    let (mut bare, mut dark) = (0, 0);
    let mut speed = Vec3::ZERO;
    let mut last = Vec3::ZERO;
    for (tick, &at) in places.iter().enumerate() {
      let now = at - last;
      let name = || format!("tick {tick} of {ship:?}, seed {seed}");
      assert!(now.horizontal_length() < 1.500_001, "{now:?}, {}", name());
      assert!(now.y.abs() <= 0.5, "{now:?}, {}", name());
      let change = (now - speed).length();
      assert!(change <= 0.02, "a change of {change}, {}", name());
      trip.climb = trip.climb.max(now.y.abs());
      (speed, last) = (now, at);
      let here = hull(at);
      let keel = f64::from(own.lo[1]) + at.y;
      let mut land = false;
      for thing in &things {
        let away = gap(&here, &thing.columns);
        land |= thing.island && away < thing.reach + 87.0;
        if away < thing.reach && keel - thing.top < 8.0 - 1e-6 {
          let early = tick < 400 && !thing.island;
          assert!(early, "{:?} in her way, {}", thing.columns, name());
          trip.close = true;
        }
      }
      let mut lamp = false;
      for stone in &stones {
        let away = gap(&here, stone);
        assert!(away >= 5.0, "a stone {stone:?} in her way, {}", name());
        lamp |= away < 100.0;
      }
      bare = if land { 0 } else { bare + 1 };
      dark = if land || lamp { 0 } else { dark + 1 };
      trip.bare = trip.bare.max(bare);
      trip.dark = trip.dark.max(dark);
    }
    assert!(speed.length() < 0.02, "she comes to rest");
    let from = route.ticks() - ShipRoute::SLEEP_BEFORE_END;
    let black = from.min(AWAKE_AT_MOST) + SLEEP;
    let at = places[black as usize];
    let eye = ship.land_cell([132, 34, 16]);
    let (x, z) = (f64::from(eye.x) + at.x, f64::from(eye.z) + at.z);
    let away = gap(&[x, z, x, z], &harbour_island(harbour));
    assert!(away >= 480.0, "the harbour is {away} away, {ship:?}, {seed}");
    trip
  }

  /// The ships of the groups `ids`.
  fn ships(
    seed: i64,
    harbour: &Harbour,
    ids: impl Iterator<Item = (i32, i32)>,
  ) -> Vec<GreatShip> {
    ids
      .filter_map(|(x, z)| {
        GreatShip::in_group(seed, harbour, ChunkPos::new(x, z))
      })
      .collect()
  }

  /// The least, the middle, the ninth of ten and the greatest of `values`.
  fn spread(mut values: Vec<f64>) -> [f64; 4] {
    values.sort_unstable_by(f64::total_cmp);
    let last = values.len() - 1;
    [0, last / 2, last * 9 / 10, last].map(|i| values[i])
  }

  #[test]
  fn r604_the_road_of_200_seeds_keeps_its_distance_and_its_pace() {
    let mut trips = Vec::new();
    for seed in 0..200 {
      let harbour = Harbour::of(seed);
      let mut moored = Moored::new();
      for ship in ships(seed, &harbour, INNER.into_iter()) {
        trips.push(sail(seed, &harbour, &ship, &mut moored));
      }
    }
    let count = trips.len();
    assert!(count > 700, "only {count} ways of 200 seeds");
    // The figures for section 5.3 of the design: least, middle, ninth of
    // ten, greatest.
    let of = |value: fn(&Trip) -> f64| {
      spread(trips.iter().map(value).collect())
    };
    let ticks = of(|t| f64::from(t.ticks));
    let dark = of(|t| f64::from(t.dark));
    let close = trips.iter().filter(|t| t.close).count();
    println!("ways: {count}, near another ship at first: {close}");
    println!("ticks: {ticks:?}");
    println!("length: {:.0?}", of(|t| t.length));
    println!("climb in a tick: {:.3?}", of(|t| t.climb));
    println!("ticks without an island: {:?}", of(|t| f64::from(t.bare)));
    println!("ticks without island or stone: {dark:?}");
    assert!(ticks[0] >= 1_467.0, "the shortest way has {}", ticks[0]);
    assert!(ticks[3] <= 6_000.0, "the longest way has {}", ticks[3]);
    // The sites do not look for ships ahead: one way in seventy passes
    // near one before she has risen. The small ones are not made anew.
    assert!(close * 25 <= count, "{close} of {count} ways begin near one");
    // The stones fill the empty stretches.
    assert!(dark[2] <= 40.0, "one way in ten is dark for {}", dark[2]);
    assert!(dark[3] <= 200.0, "the darkest way for {}", dark[3]);
  }

  #[test]
  fn r604_the_shortest_and_most_bent_ways_keep_the_same_limits() {
    // The groups round the harbour have ships that lie just 1,000 blocks
    // before the quay and as far aside of it.
    let mut least = f64::INFINITY;
    let mut count = 0;
    for seed in 0..25 {
      let harbour = Harbour::of(seed);
      let BlockPos { x, z, .. } = harbour.centre();
      let (x, z) = (x.div_euclid(960), z.div_euclid(960));
      let ids = (0..25).map(|i| (x - 2 + i % 5, z - 2 + i / 5));
      let mut moored = Moored::new();
      for ship in ships(seed, &harbour, ids) {
        let trip = sail(seed, &harbour, &ship, &mut moored);
        least = least.min(trip.length);
        count += 1;
      }
    }
    assert!(count > 150, "only {count} ways");
    assert!(least < 1_400.0, "the shortest has {least} blocks");
  }

  #[test]
  fn r604_a_road_leads_from_the_mooring_exactly_to_the_quay() {
    let harbour = Harbour::of(SEED);
    let all = ships(SEED, &harbour, INNER.into_iter());
    assert!(all.len() >= 2, "ships near the origin");
    for ship in all {
      let route = ShipRoute::of(SEED, &harbour, &ship);
      let BlockPos { x, y, z } = ship.mooring();
      let quay = route.end().add(x, y, z);
      assert_eq!(quay, harbour.quay(ship.heading()));
      let ticks = f64::from(route.ticks());
      assert_eq!(route.at(-3.0), Vec3::ZERO);
      assert_eq!(route.at(0.0), Vec3::ZERO);
      let BlockPos { x, y, z } = route.end();
      let end = Vec3::new(f64::from(x), f64::from(y), f64::from(z));
      assert_eq!(route.at(ticks), end);
      assert_eq!(route.at(ticks + 500.0), end);
      // She waits for the sleeper one tick before the end, at rest.
      assert!((route.at(ticks - 1.0) - end).length() < 0.002);
      assert!(route.at(1.0).length() < 0.002);
      // Up and aside before she goes ahead.
      let first = route.at(100.0);
      let (dx, _, dz) = ship.heading().offset();
      let ahead = first.x * f64::from(dx) + first.z * f64::from(dz);
      assert!(ahead.abs() < 1e-9, "{ahead} ahead at tick 100");
      assert!(first.y > 0.5 && first.horizontal_length() > 5.0);
    }
  }

  #[test]
  fn r604_time_and_place_on_the_road_are_each_others_other_way() {
    let harbour = Harbour::of(SEED);
    for ship in ships(SEED, &harbour, INNER.into_iter()) {
      let route = ShipRoute::of(SEED, &harbour, &ship);
      let last = route.ahead as i32;
      for ahead in (1..last).step_by(37) {
        let time = route.time_over(f64::from(ahead));
        let back = route.place(time)[0];
        let off = (back - f64::from(ahead)).abs();
        assert!(off < 1e-6, "{ahead} ahead comes back as {back}");
      }
    }
  }

  #[test]
  fn r604_the_stones_stand_at_the_windows_and_know_when_they_are_passed() {
    let c = Content::get();
    let harbour = Harbour::of(SEED);
    let mut sides = [0, 0];
    for ship in ships(SEED, &harbour, INNER.into_iter()) {
      let route = ShipRoute::of(SEED, &harbour, &ship);
      let (dx, _, dz) = ship.heading().offset();
      let (sx, _, sz) = ship.heading().rotate_cw().offset();
      let mooring = ship.mooring();
      let mut passed = 0;
      for stone in route.stones() {
        assert!(stone.passed > passed, "they come in their order");
        passed = stone.passed;
        let BlockPos { x, y, z } = stone.lamp;
        let (x, z) = (x - mooring.x, z - mooring.z);
        let ahead = dx * x + dz * z;
        let aside = sx * x + sz * z;
        assert!(ahead >= 160 && f64::from(ahead) <= route.ahead - 400.0);
        // The stern is 120 blocks past it in the tick that it names.
        let stern = |tick: u32| route.place(f64::from(tick))[0] - 36.0;
        assert!(stern(passed) >= f64::from(ahead + 120) - 1e-6);
        assert!(stern(passed - 1) < f64::from(ahead + 120));
        // The bridge passes it on its layer, some way beside.
        let time = route.time_over(f64::from(ahead - 96));
        let [_, across, deck] = route.place(time);
        let height = f64::from(y) - deck - 14.0;
        assert!(height.abs() <= 0.5, "{height} beside the windows");
        let port = across + 44.0 - f64::from(aside);
        let starboard = f64::from(aside) - across - 76.0;
        let beside = port.max(starboard);
        assert!(beside >= 15.0, "{beside} beside her");
        sides[usize::from(starboard > port)] += 1;
        assert_eq!(stone.cells(c).len(), 19);
      }
    }
    assert!(sides[0] > 10 && sides[1] > 10, "on both sides: {sides:?}");
  }

  #[test]
  fn r604_a_road_is_a_function_of_the_seed_and_the_ship() {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::End, SEED, c);
    let harbour = Harbour::of(SEED);
    for ship in ships(SEED, &harbour, INNER.into_iter()) {
      let route = ShipRoute::of(SEED, &harbour, &ship);
      assert_eq!(route, g.ship_route(&ship));
      let middle = f64::from(route.ticks()) / 2.0;
      let first = route.at(middle);
      route.at(17.0);
      assert_eq!(route.at(middle), first, "whatever was asked before");
    }
  }

  #[test]
  fn r642_the_ship_of_the_harbour_sails_2400_blocks_straight_out() {
    let c = Content::get();
    for seed in 0..20 {
      let harbour = Harbour::of(seed);
      let ship = GreatShip::of_harbour(&harbour);
      let route = ShipRoute::outward(seed, &harbour, &ship);
      assert_eq!(route.end(), BlockPos::new(2_400, 0, 0));
      assert_eq!(route.ticks(), 2_400, "1,600 at speed, and the two ends");
      // Two minutes, of which he is awake for 57 seconds and a half.
      let awake = route.ticks() - ShipRoute::SLEEP_BEFORE_END;
      assert_eq!(awake, 1_150);
      assert_eq!(route.at(0.0), Vec3::ZERO);
      let mut last = Vec3::ZERO;
      for tick in 0..=route.ticks() {
        let at = route.at(f64::from(tick));
        let step = at - last;
        assert!((-1e-9..1.500_001).contains(&step.x), "{step:?}");
        assert!(step.y.abs() <= 0.5, "{step:?} at {tick}, seed {seed}");
        // Beside the pier she slides away from it, and nowhere else.
        assert!((0.0..=9.0).contains(&at.z), "{at:?}");
        last = at;
      }
      let g = Generator::for_dimension(DimensionId::End, seed, c);
      assert_eq!(g.ship_route(&ship), route);
    }
  }

  #[test]
  fn r642_the_stones_of_the_way_out_keep_away_from_the_harbour() {
    let harbour = Harbour::of(SEED);
    let ship = GreatShip::of_harbour(&harbour);
    let route = ShipRoute::outward(SEED, &harbour, &ship);
    assert!(route.stones().len() > 15, "{}", route.stones().len());
    for stone in route.stones() {
      let east = stone.lamp.x - harbour.centre().x;
      assert!(east >= 160, "a stone {east} blocks east of the middle");
    }
  }
}
