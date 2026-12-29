//! NearShip: one End ship in range of the player, as the session keeps her
//! from tick to tick (docs/end_ship_design.md, 4, 7.11; R605).
//!
//! Her blocks lie in the docks and never move. Where she is seen her drift
//! says, and that follows from the record of the level alone
//! (`NearShip::place_by`), so a load finds her where she was.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, Content};
use haiku_core::{
  BlockPos, ChunkPos, ChunkRect, Direction, Drift, Vec3, CHUNK_WIDTH,
};
use haiku_gen::{
  pier_cells, CellBox, Generator, GreatShip, RoadStone, ShipRoute,
};
use haiku_save::{EndRecord, Voyage, VoyageStage, CLOCK_PER_TICK};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks round the hull of a ship that belong to her docks and stay
/// loaded with them (APPROX, R605). A chunk is drawn and ticks once it is
/// `Full`, which needs two more rings of chunks round it, so the first ring
/// round her hull is `Full` too.
pub(crate) const DOCK_RING: i32 = 3;

/// The blocks round the hull in which nobody builds and which must be free
/// of a player's work for a ship to lie there (APPROX, R605).
const HULL_ROOM: i32 = 5;

/// The same for the pier when its site is looked through (APPROX, R605).
const PIER_ROOM: i32 = 1;

/// How far ahead of the mooring the first stones of the road lie, in
/// blocks: those that are seen from the bridge of a ship at her pier
/// (APPROX, R605).
const FIRST_STONES: i32 = 450;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One End ship in range of the player.
#[derive(Debug)]
pub(crate) struct NearShip {
  /// The ship herself.
  pub(crate) ship: GreatShip,
  /// Her way to the harbour. It takes some 2 ms to work out, so it is kept.
  pub(crate) route: ShipRoute,
  /// Where she is seen, at the last tick and at this one.
  pub(crate) drift: Drift,
  /// Whether her site was looked through and found free: only then has she
  /// air, wards and a pier (section 4.4 of the design).
  pub(crate) open: bool,
  /// Whether she is in range: drawn, and her docks are kept loaded.
  pub(crate) shown: bool,
  /// The land chunks of her site that are still to be looked through. Empty
  /// once the level has the answer.
  pub(crate) unseen: Vec<ChunkPos>,
  /// The first floor cell of her pier in each chunk that it meets, with its
  /// block. A chunk without it has not got its part of the pier.
  pub(crate) keystones: Vec<(BlockPos, BlockStateId)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NearShip {
  /// `ship` as she comes into range in a world whose level holds `end`: at
  /// rest at the place that the record gives her, and not shown yet.
  pub(crate) fn new(
    generator: &Generator,
    ship: GreatShip,
    end: &EndRecord,
  ) -> NearShip {
    let mut near = NearShip {
      ship,
      route: generator.ship_route(&ship),
      drift: Drift::MOORED,
      open: end.site(ship.id()) == Some(true),
      shown: false,
      unseen: Vec::new(),
      keystones: keystones(&ship, generator.content()),
    };
    if end.site(ship.id()).is_none() {
      near.unseen = near.site_columns();
    }
    let now = near.place_by(end);
    near.drift = Drift { prev: now, now };
    near
  }

  /// The id of her site.
  pub(crate) fn id(&self) -> ChunkPos {
    self.ship.id()
  }

  /// Her voyage in the record `end`, `None` while she simply lies at her
  /// pier.
  pub(crate) fn voyage(&self, end: &EndRecord) -> Option<Voyage> {
    end.voyage.filter(|voyage| voyage.ship == self.id())
  }

  /// What the record `end` adds to a place of her docks to get the place in
  /// the land where it is seen now.
  pub(crate) fn place_by(&self, end: &EndRecord) -> Vec3 {
    let Some(voyage) = self.voyage(end) else {
      return Drift::MOORED.now;
    };
    match voyage.stage {
      VoyageStage::Waking => Drift::MOORED.now,
      VoyageStage::Sailing => {
        let ticks = f64::from(voyage.clock) / f64::from(CLOCK_PER_TICK);
        Drift::MOORED.now + self.route.at(ticks)
      }
      VoyageStage::Docked => Drift::resting(self.route.end()).now,
    }
  }

  /// Brings her drift up to this tick, from the record `end`.
  ///
  /// Only under way does she move from the one tick to the next. At her pier
  /// and at the quay she is at rest at once, also when she was far from it a
  /// tick ago: she comes home unseen (section 4.1 of the design), and to the
  /// quay in the black of the sleep (16.3). As a step such a way would throw
  /// about whatever lies in her air there.
  pub(crate) fn follow(&mut self, end: &EndRecord) {
    let now = self.place_by(end);
    let sails =
      self.voyage(end).is_some_and(|v| v.stage == VoyageStage::Sailing);
    self.drift = if sails {
      self.drift.step(now)
    } else {
      Drift { prev: now, now }
    };
  }

  /// The chunks of her docks: those of her hull and gangway and
  /// `DOCK_RING` more on every side.
  pub(crate) fn docks(&self) -> ChunkRect {
    self.ship.chunks().grown(DOCK_RING)
  }

  /// The chunks of the land over which she is seen now.
  pub(crate) fn seen_chunks(&self) -> ChunkRect {
    let docks = self.ship.chunks();
    let width = f64::from(CHUNK_WIDTH);
    let (x, z) = (self.drift.now.x / width, self.drift.now.z / width);
    let low = |chunk: i32, by: f64| (f64::from(chunk) + by).floor() as i32;
    let high = |chunk: i32, by: f64| (f64::from(chunk) + by).ceil() as i32;
    ChunkRect {
      lo: ChunkPos::new(low(docks.lo.x, x), low(docks.lo.z, z)),
      hi: ChunkPos::new(high(docks.hi.x, x), high(docks.hi.z, z)),
    }
  }

  /// The distance in chunks from the land chunk `land` to her place at her
  /// own pier, hull or pier, whichever is nearer.
  pub(crate) fn home_distance(ship: &GreatShip, land: ChunkPos) -> i32 {
    let hull = chunks_of(&ship.hull_at_pier()).distance(land);
    hull.min(chunks_of(&ship.pier()).distance(land))
  }

  /// The distance in blocks from the dock place `at` to her hull box.
  pub(crate) fn away(&self, at: Vec3) -> f64 {
    distance_to(&self.ship.hull(), at)
  }

  /// The boxes of the land that must hold nothing of a player's for a ship
  /// to lie at the site: that of the hull, all air by nature, and that of
  /// the pier, which begins on the island.
  ///
  /// The pier of the harbour's own ship is that of the quay, on the paving
  /// of the harbour, which would pass for the work of a player. So her site
  /// is the box of her hull alone, given twice (R642).
  pub(crate) fn site_boxes(&self) -> [CellBox; 2] {
    let hull = self.ship.hull_at_pier().expand(HULL_ROOM);
    let pier = if self.ship.is_of_harbour() {
      hull
    } else {
      self.ship.pier().expand(PIER_ROOM)
    };
    [hull, pier]
  }

  /// The smallest rectangle of chunks round `site_boxes`.
  pub(crate) fn site_chunks(&self) -> ChunkRect {
    let [hull, pier] = self.site_boxes().map(|part| chunks_of(&part));
    ChunkRect {
      lo: ChunkPos::new(hull.lo.x.min(pier.lo.x), hull.lo.z.min(pier.lo.z)),
      hi: ChunkPos::new(hull.hi.x.max(pier.hi.x), hull.hi.z.max(pier.hi.z)),
    }
  }

  /// The chunks that hold a part of `site_boxes`, each once.
  fn site_columns(&self) -> Vec<ChunkPos> {
    let parts = self.site_boxes().map(|part| chunks_of(&part));
    let holds = |pos: &ChunkPos| parts.iter().any(|p| p.contains(*pos));
    self.site_chunks().positions().filter(holds).collect()
  }

  /// The boxes of her cells, in the docks and in the land, that nobody
  /// builds or breaks in and in which no hostile creature may be: the hull
  /// in the docks and at her pier with the blocks round it, the gangway,
  /// the pier, and at the quay the hull there.
  ///
  /// The place at her pier stays hers while she is away, or she would come
  /// home into what was built there.
  pub(crate) fn guarded(&self, end: &EndRecord) -> Vec<CellBox> {
    let ship = &self.ship;
    let mut out = vec![
      ship.hull().expand(HULL_ROOM),
      ship.gangway(),
      ship.hull_at_pier().expand(HULL_ROOM),
      ship.pier(),
    ];
    let docked =
      self.voyage(end).is_some_and(|v| v.stage == VoyageStage::Docked);
    if docked {
      let BlockPos { x, y, z } = self.route.end();
      out.push(ship.hull_at_pier().shift(x, y, z).expand(HULL_ROOM));
    }
    out
  }

  /// Whether she, as the record `end` has her, takes the south quay from the
  /// harbour's own ship, or is about to (docs/dragon_design.md, 9.3; R642):
  /// she is another one, comes in to the east, and lies there or is nearer
  /// to the end of her way than a player aboard stays awake.
  pub(crate) fn takes_the_quay(&self, end: &EndRecord) -> bool {
    if !self.waits_for_the_quay() {
      return false;
    }
    self.voyage(end).is_some_and(|voyage| match voyage.stage {
      VoyageStage::Waking => false,
      VoyageStage::Sailing => voyage.clock > self.waiting_clock(),
      VoyageStage::Docked => true,
    })
  }

  /// Whether she is a ship of an outer island that comes in to the east.
  /// The harbour's own ship lies at that quay, so she has none to come to
  /// (R642).
  pub(crate) fn waits_for_the_quay(&self) -> bool {
    let east = self.ship.heading() == Direction::East;
    east && !self.ship.is_of_harbour()
  }

  /// The clock at which a ship that finds her quay taken waits in the air:
  /// `ShipRoute::SLEEP_BEFORE_END` before the end of her way (R642).
  pub(crate) fn waiting_clock(&self) -> u32 {
    let ticks = self.route.ticks();
    let awake = ticks.saturating_sub(ShipRoute::SLEEP_BEFORE_END);
    awake * CLOCK_PER_TICK
  }

  /// Whether `stone` is one of the first of her road, which are seen from
  /// her bridge while she lies at her pier.
  pub(crate) fn is_first(&self, stone: &RoadStone) -> bool {
    let (dx, _, dz) = self.ship.heading().offset();
    let from = self.ship.mooring();
    let ahead = dx * (stone.lamp.x - from.x) + dz * (stone.lamp.z - from.z);
    ahead < FIRST_STONES
  }
}

/// The first floor cell of the pier of `ship` in each chunk that the pier
/// meets, with its block.
fn keystones(
  ship: &GreatShip,
  c: &Content,
) -> Vec<(BlockPos, BlockStateId)> {
  let floor = ship.mooring().y - 1;
  let mut out: Vec<(BlockPos, BlockStateId)> = Vec::new();
  for (at, state) in pier_cells(ship.heading(), ship.mooring(), c) {
    let first = out.iter().all(|(key, _)| key.chunk() != at.chunk());
    if at.y == floor && first {
      out.push((at, state));
    }
  }
  out
}

/// The chunks that hold the columns of `area`.
fn chunks_of(area: &CellBox) -> ChunkRect {
  ChunkRect {
    lo: BlockPos::new(area.lo[0], 0, area.lo[2]).chunk(),
    hi: BlockPos::new(area.hi[0], 0, area.hi[2]).chunk(),
  }
}

/// The distance from `at` to the nearest point of `area`, 0 inside.
pub(crate) fn distance_to(area: &CellBox, at: Vec3) -> f64 {
  let beyond = |v: f64, axis: usize| {
    let (lo, hi) = (f64::from(area.lo[axis]), f64::from(area.hi[axis]));
    v - v.clamp(lo, hi + 1.0)
  };
  Vec3::new(beyond(at.x, 0), beyond(at.y, 1), beyond(at.z, 2)).length()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::DimensionId;

  use super::*;

  /// The ship nearest to the origin in the End of the world with seed 5, as
  /// she comes into range of a level with the record `end`.
  fn near(end: &EndRecord) -> NearShip {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::End, 5, c);
    let ship = g.great_ship_nearest(0, 0, &[]).expect("a ship");
    NearShip::new(&g, ship, end)
  }

  #[test]
  fn r605_every_chunk_that_the_pier_meets_has_one_keystone_of_its_floor() {
    let near = near(&EndRecord::default());
    let c = Content::get();
    let ship = &near.ship;
    let cells = pier_cells(ship.heading(), ship.mooring(), c);
    let mut chunks: Vec<ChunkPos> =
      cells.iter().map(|(at, _)| at.chunk()).collect();
    chunks.sort_unstable();
    chunks.dedup();
    let mut keyed: Vec<ChunkPos> =
      near.keystones.iter().map(|(at, _)| at.chunk()).collect();
    keyed.sort_unstable();
    assert_eq!(keyed, chunks);
    for key in &near.keystones {
      assert!(cells.contains(key), "{key:?} is a cell of the pier");
      assert_eq!(key.0.y, ship.mooring().y - 1, "of its floor");
      assert_ne!(key.1, BlockStateId::AIR);
    }
  }

  #[test]
  fn r605_a_site_is_looked_through_wherever_hull_and_pier_reach() {
    let near = near(&EndRecord::default());
    assert!(!near.open && !near.shown);
    let parts = near.site_boxes();
    for part in &parts {
      for x in [part.lo[0], part.hi[0]] {
        for z in [part.lo[2], part.hi[2]] {
          let chunk = BlockPos::new(x, 0, z).chunk();
          assert!(near.unseen.contains(&chunk), "{chunk:?}");
          assert!(near.site_chunks().contains(chunk), "{chunk:?}");
        }
      }
    }
    let holds = |pos: &ChunkPos| {
      parts.iter().any(|part| chunks_of(part).contains(*pos))
    };
    assert!(near.unseen.iter().all(holds), "and nowhere else");
    let mut once = near.unseen.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), near.unseen.len(), "each chunk once");
  }

  #[test]
  fn r605_a_ship_is_seen_over_the_chunks_where_her_drift_puts_her() {
    let mut near = near(&EndRecord::default());
    let docks = near.ship.chunks();
    let first = docks.lo.block(0, 0, 0);
    let last = docks.hi.block(15, 0, 15).add(1, 0, 1);
    for by in [0.0, 0.25, 15.75, 16.0, 700.5, -0.25, -31.0] {
      let now = Drift::MOORED.now + Vec3::new(by, 3.0, -by);
      near.drift = Drift { prev: now, now };
      let seen = near.seen_chunks();
      // The corners of the docks' columns, a hair inside.
      let corner = |x: i32, z: i32, into: f64| {
        let at = Vec3::new(f64::from(x) + into, 0.0, f64::from(z) + into);
        BlockPos::containing(at + now).chunk()
      };
      assert_eq!(seen.lo, corner(first.x, first.z, 0.01), "{by}");
      assert_eq!(seen.hi, corner(last.x, last.z, -0.01), "{by}");
    }
  }

  #[test]
  fn r605_the_place_at_the_quay_is_guarded_while_she_lies_there() {
    let mut end = EndRecord::default();
    let near = near(&end);
    let ship = &near.ship;
    let home = ship.hull_at_pier();
    let at_pier = near.guarded(&end);
    assert_eq!(at_pier.len(), 4);
    for part in [ship.hull(), ship.gangway(), home, ship.pier()] {
      let inside = |b: &CellBox| b.clip(&part) == Some(part);
      assert!(at_pier.iter().any(inside), "{part:?}");
    }
    let mut voyage = Voyage {
      ship: ship.id(),
      stage: VoyageStage::Sailing,
      clock: 0,
    };
    end.voyage = Some(voyage);
    assert_eq!(near.guarded(&end), at_pier, "nothing is warded in flight");
    voyage.stage = VoyageStage::Docked;
    end.voyage = Some(voyage);
    let at_quay = near.guarded(&end);
    assert_eq!(at_quay[..4], at_pier[..]);
    let BlockPos { x, y, z } = near.route.end();
    assert_eq!(at_quay[4], home.shift(x, y, z).expand(HULL_ROOM));
    // Another ship at the quay is no matter of hers.
    voyage.ship = ChunkPos::new(ship.id().x + 1, ship.id().z);
    end.voyage = Some(voyage);
    assert_eq!(near.guarded(&end), at_pier);
  }

  #[test]
  fn r605_only_a_ship_under_way_has_a_speed() {
    let mut end = EndRecord::default();
    let mut near = near(&end);
    let mut put = |stage: VoyageStage, ticks: u32| {
      end.voyage = Some(Voyage {
        ship: near.id(),
        stage,
        clock: ticks * CLOCK_PER_TICK,
      });
      near.follow(&end);
      near.drift
    };
    assert_eq!(put(VoyageStage::Waking, 300), Drift::MOORED);
    assert_eq!(put(VoyageStage::Sailing, 0), Drift::MOORED);
    let first = put(VoyageStage::Sailing, 700);
    let second = put(VoyageStage::Sailing, 701);
    assert_eq!(second.prev, first.now);
    assert_ne!(second.speed(), Vec3::ZERO);
    // The sleep takes her to the quay from the middle of her way.
    let quay = put(VoyageStage::Docked, 0);
    assert_eq!(quay, Drift::resting(near.route.end()));
    near.follow(&EndRecord::default());
    assert_eq!(near.drift, Drift::MOORED, "she is home");
  }

  #[test]
  fn r605_the_first_stones_lie_within_450_blocks_of_the_mooring() {
    let near = near(&EndRecord::default());
    let stones = near.route.stones();
    let first = stones.iter().take_while(|s| near.is_first(s)).count();
    // One every 48 blocks from 160 on; one inside an island is left out.
    assert!((1..=7).contains(&first), "{first} first stones");
    assert!(stones[first..].iter().all(|s| !near.is_first(s)));
  }
}
