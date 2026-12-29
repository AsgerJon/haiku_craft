//! Fleet: the End ships in range of the player, and the arithmetic between
//! the land and their docks (docs/end_ship_design.md, 2 and 7.11; R605).
//!
//! THE TWO SPACES. A ship's blocks lie in the docks, far east of the land,
//! and her drift says where in the land they are seen: `land = dock +
//! drift`. Every body has its coordinates in one of the two, and nothing on
//! the screen moves when it goes over from one to the other, since the
//! drift is added in that very tick (`Fleet::crossing`).
//!
//! THE AIR OF A SHIP. A body of the land that comes within `AIR_IN` blocks
//! of her hull box is taken aboard, and one aboard is let go when no part of
//! it is over the last plank of the gangway any more: `PLANK` blocks and
//! half its width from the box, 6.3 for the player. Between the two it stays
//! where it is, so nobody flickers at the border. The gangway, whose last
//! three rows exist in the land too, has a floor on both sides of the
//! border.
//!
//! ONLY IN THE END. In the other dimensions the same coordinates are
//! ordinary land. The fleet is empty there, and every function gives back
//! what it was given.
//!
//! No world is in it, so it is tested alone.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  in_docks, BlockPos, ChunkPos, DimensionId, Drift, Vec3,
};
use haiku_gen::{Generator, GreatShip};
use haiku_mobs::NoSpawnZones;
use haiku_save::{EndRecord, Voyage};

use crate::near_ship::{distance_to, NearShip, DOCK_RING};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How near to the hull box of a ship a body of the land is taken aboard,
/// in blocks (APPROX, R605): when its feet have passed the last row of the
/// pier, which the gangway repeats.
pub(crate) const AIR_IN: f64 = 4.0;

/// How far the gangway sticks out of the hull box, in blocks: its six rows.
/// A body aboard is let go beyond that and half its own width (APPROX,
/// R605), so whatever still touches the last plank is aboard, and what
/// slides off its end finds the pier under it in the same tick.
const PLANK: f64 = 6.0;

/// The chunks beyond the load radius within which a ship comes into range
/// (APPROX, R605).
pub(crate) const RANGE_IN: i32 = 4;

/// The chunks beyond the load radius at which she is put away again
/// (APPROX, R605).
pub(crate) const RANGE_OUT: i32 = 6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the ships in `Fleet::near` were gathered for: the land chunk that
/// the player is seen in, the chunk he is in, the load radius, the ship of
/// the voyage, how many sites have their answer, and whether another ship
/// has the south quay (R642). While it stays the same, so do they.
type Round = (ChunkPos, ChunkPos, i32, Option<ChunkPos>, usize, bool);

/// The End ships in range of the player (R605).
#[derive(Debug)]
pub(crate) struct Fleet {
  /// Whether the player is in the End, the one dimension with docks.
  pub(crate) in_end: bool,
  /// The ships in range: that of the voyage first, then the one in whose
  /// docks the player is, then the others by the ids of their sites.
  pub(crate) near: Vec<NearShip>,
  /// How much of a tick the clock of the ship under way goes on in this
  /// tick, in `CLOCK_PER_TICK` parts (`Session::tick_voyage`): 0 while she
  /// is held. A load begins with 0, so she gathers way.
  pub(crate) pace: u32,
  /// The wards that the world was given last. A new world has none.
  pub(crate) wards: Vec<(BlockPos, BlockPos)>,
  /// The zones in which no hostile creature may be, as they were at the
  /// last tick: every one that stands there is removed.
  pub(crate) zones: NoSpawnZones,
  /// The zones in which none may appear, which the entity store was given
  /// last: `zones`, and the stage of the dragon while it stands (R640).
  pub(crate) no_spawn: NoSpawnZones,
  /// What `near` was gathered for, `None` before the first time.
  round: Option<Round>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Fleet {
  /// The fleet of a level before its first tick and at each entry into a
  /// dimension: the ship of the voyage in the record `end`, with her way
  /// and with the drift of its clock as that of both ticks.
  ///
  /// It has to be there before any land is asked for. Without her drift the
  /// player aboard her would be taken for one at her pier.
  ///
  /// # Panics
  ///
  /// When the record names a ship that this world does not have.
  pub(crate) fn opened(
    generator: &Generator,
    dimension: DimensionId,
    end: &EndRecord,
  ) -> Fleet {
    let away = voyager(generator, end);
    let near = away.map(|ship| NearShip::new(generator, ship, end));
    Fleet {
      in_end: dimension == DimensionId::End,
      near: near.into_iter().collect(),
      pace: 0,
      wards: Vec::new(),
      zones: NoSpawnZones::none(),
      no_spawn: NoSpawnZones::none(),
      round: None,
    }
  }

  /// Works out which ships are in range of a player whose own place is `at`
  /// and whose load radius is `reach` chunks, and which of them are shown.
  ///
  /// The ship of the voyage and the one in whose docks he is are in range
  /// whatever a distance says. Of the others those come into range whose
  /// hull or pier lies within `RANGE_IN` chunks of the load radius, and they
  /// leave it beyond `RANGE_OUT`. A refused site has no ship.
  ///
  /// The harbour's own ship is not there while another one has her quay, or
  /// two hulls would lie in one place (`NearShip::takes_the_quay`; R642). In
  /// a level of before the town such a ship may have docked already. Who is
  /// in the docks of the harbour's own ship finds her all the same.
  ///
  /// The generator is asked only when the player enters another chunk or a
  /// site gets its answer.
  ///
  /// # Panics
  ///
  /// As `opened`.
  pub(crate) fn gather(
    &mut self,
    generator: &Generator,
    end: &EndRecord,
    at: Vec3,
    reach: i32,
  ) {
    if !self.in_end {
      return;
    }
    let land = BlockPos::containing(self.to_land(at)).chunk();
    let own = BlockPos::containing(at).chunk();
    let away = end.voyage.map(|voyage| voyage.ship);
    let taken = self.near.iter().any(|near| near.takes_the_quay(end));
    let round = (land, own, reach, away, end.sites.len(), taken);
    if self.round != Some(round) {
      self.round = Some(round);
      let mut wanted: Vec<GreatShip> = Vec::new();
      wanted.extend(voyager(generator, end));
      wanted.extend(docked_at(generator, at));
      for ship in generator.great_ships_near(land, reach + RANGE_OUT) {
        if taken && ship.is_of_harbour() {
          continue;
        }
        let known = self.near.iter().any(|near| near.id() == ship.id());
        let away = NearShip::home_distance(&ship, land);
        let refused = end.site(ship.id()) == Some(false);
        if !refused && (known || away <= reach + RANGE_IN) {
          wanted.push(ship);
        }
      }
      self.keep(generator, end, wanted);
    }
    let aboard = self.aboard(at).map(NearShip::id);
    for near in &mut self.near {
      let away = near.seen_chunks().distance(land);
      let refused = end.site(near.id()) == Some(false);
      let rim = if near.shown { RANGE_OUT } else { RANGE_IN };
      let in_range = away <= reach + rim;
      near.shown = aboard == Some(near.id()) || (in_range && !refused);
    }
  }

  /// Makes `near` the ships `wanted`, in their order and each once. One that
  /// was in range keeps her way, her drift and what was looked through.
  fn keep(
    &mut self,
    generator: &Generator,
    end: &EndRecord,
    wanted: Vec<GreatShip>,
  ) {
    let mut before = std::mem::take(&mut self.near);
    for ship in wanted {
      if self.near.iter().any(|near| near.id() == ship.id()) {
        continue;
      }
      let known = before.iter().position(|near| near.id() == ship.id());
      let mut near = match known {
        Some(place) => before.swap_remove(place),
        None => NearShip::new(generator, ship, end),
      };
      near.open = end.site(ship.id()) == Some(true);
      self.near.push(near);
    }
  }

  /// Brings the drift of every ship up to this tick, from the record `end`
  /// (`NearShip::follow`).
  pub(crate) fn follow(&mut self, end: &EndRecord) {
    for near in &mut self.near {
      near.follow(end);
    }
  }

  /// Puts every ship at rest where the record `end` has her now.
  ///
  /// What wrote the record since the last `follow` is a command that set the
  /// clock of a voyage, or the sleep that docked her: what lies between the
  /// two places is no way that she sailed, and gives nobody a speed. When
  /// nothing has changed it, she stays where she is.
  pub(crate) fn settle(&mut self, end: &EndRecord) {
    for near in &mut self.near {
      let now = near.place_by(end);
      near.drift = Drift { prev: now, now };
    }
  }

  /// The ship `id`, if she is in range.
  pub(crate) fn ship(&self, id: ChunkPos) -> Option<&NearShip> {
    self.near.iter().find(|near| near.id() == id)
  }

  /// The ship of the voyage `voyage`.
  ///
  /// # Panics
  ///
  /// When she is not in range, which `gather` and `opened` see to in the
  /// End.
  pub(crate) fn sailing(&self, voyage: &Voyage) -> &NearShip {
    self
      .ship(voyage.ship)
      .expect("the ship of the voyage is always in range")
  }

  /// Whether `at` is a place of the docks.
  pub(crate) fn holds(&self, at: Vec3) -> bool {
    self.in_end && in_docks(at)
  }

  /// The ship in whose docks the place `at` lies, the nearest one where the
  /// docks of two meet; `None` in the land and in the docks of nobody.
  pub(crate) fn aboard(&self, at: Vec3) -> Option<&NearShip> {
    if !self.holds(at) {
      return None;
    }
    let chunk = BlockPos::containing(at).chunk();
    let docked = |near: &&NearShip| near.docks().contains(chunk);
    let nearer =
      |a: &&NearShip, b: &&NearShip| a.away(at).total_cmp(&b.away(at));
    self.near.iter().filter(docked).min_by(nearer)
  }

  /// The drift of the space that the place `at` lies in: none in the land,
  /// and in the docks of a ship in range hers, wherever she is. A place in
  /// the docks of nobody gets that of a ship at her pier.
  pub(crate) fn drift_of(&self, at: Vec3) -> Drift {
    if !self.holds(at) {
      return Drift::NONE;
    }
    self.aboard(at).map_or(Drift::MOORED, |near| near.drift)
  }

  /// Where the place `at` is seen in the land.
  pub(crate) fn to_land(&self, at: Vec3) -> Vec3 {
    at + self.drift_of(at).now
  }

  /// The place `land` of the land as a body there has it: a place of the
  /// docks when it lies in the air of a ship.
  pub(crate) fn own_space(&self, land: Vec3) -> Vec3 {
    self.in_air(land).map_or(land, |near| land - near.drift.now)
  }

  /// The place `at` in the coordinates of somebody at `ear`, `partial` of
  /// the way from the last tick to this one: what sounds aboard a ship under
  /// way goes along with her in every frame (R608).
  pub(crate) fn between(&self, at: Vec3, ear: Vec3, partial: f32) -> Vec3 {
    at + self.drift_of(at).at(partial) - self.drift_of(ear).at(partial)
  }

  /// What a body of the width `width` with its feet at `at` has to add to
  /// its place and to that of the last tick when it goes over into the
  /// other space in this tick (`Body::cross`); `None` when it stays in its
  /// own.
  ///
  /// It asks only where the body is and never whether a ship has let go of
  /// her pier, so no change of space comes at the moment in which she does.
  /// While she leaves or comes in her plank is not level with the pier, and
  /// it is for the caller to set a body upon it (`Session::cross_airs`). A
  /// place in the docks of nobody stays there: what lies on the deck of a
  /// ship that has just been put away must not fall into the land.
  pub(crate) fn crossing(
    &self,
    at: Vec3,
    width: f64,
  ) -> Option<(Vec3, Vec3)> {
    if self.holds(at) {
      let near = self.aboard(at)?;
      let Drift { prev, now } = near.drift;
      let last = PLANK + 0.5 * width;
      return (near.away(at) > last).then_some((now, prev));
    }
    let Drift { prev, now } = self.in_air(at)?.drift;
    Some((-now, -prev))
  }

  /// The ship whose air holds the place `land` of the land, the nearest one
  /// of two. Only an open ship has air.
  fn in_air(&self, land: Vec3) -> Option<&NearShip> {
    if self.holds(land) {
      return None;
    }
    let mut best: Option<(f64, &NearShip)> = None;
    for near in self.near.iter().filter(|near| near.open) {
      let away = near.away(land - near.drift.now);
      if away <= AIR_IN && best.is_none_or(|(least, _)| away < least) {
        best = Some((away, near));
      }
    }
    best.map(|(_, near)| near)
  }
}

/// The ship of the voyage in the record `end`; `None` when nobody is away,
/// and from a generator that does not fill the End.
///
/// # Panics
///
/// When the world has no such ship: the sites follow from the seed, so the
/// record is that of another world.
fn voyager(generator: &Generator, end: &EndRecord) -> Option<GreatShip> {
  if generator.dimension() != DimensionId::End {
    return None;
  }
  end.voyage.map(|voyage| {
    generator
      .great_ship(voyage.ship)
      .expect("the ship of a voyage lies at a site of its world")
  })
}

/// The ship in whose docks the place `at` lies, whether she is known or
/// not, the nearest one where the docks of two meet.
fn docked_at(generator: &Generator, at: Vec3) -> Option<GreatShip> {
  if !in_docks(at) {
    return None;
  }
  let own = BlockPos::containing(at).chunk();
  let pier = BlockPos::containing(at + Drift::MOORED.now).chunk();
  let away = |ship: &GreatShip| distance_to(&ship.hull(), at);
  generator
    .great_ships_near(pier, DOCK_RING)
    .into_iter()
    .filter(|ship| ship.chunks().grown(DOCK_RING).contains(own))
    .min_by(|a, b| away(a).total_cmp(&away(b)))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;
  use haiku_core::{ChunkRect, Direction, CHUNK_WIDTH};
  use haiku_gen::{CellBox, ShipPlan, ShipRoute, HARBOUR_SHIP};
  use haiku_save::{VoyageStage, CLOCK_PER_TICK};

  use super::*;

  /// The seed of the worlds of the tests.
  const SEED: i64 = 5;

  /// The load radius of the tests, in chunks.
  const REACH: i32 = 4;

  /// The width of a player, who is let go at 6.3 blocks.
  const WIDTH: f64 = 0.6;

  /// The generator of `dimension` in the test world.
  fn generator(dimension: DimensionId) -> Generator {
    Generator::for_dimension(dimension, SEED, Content::get())
  }

  /// The ship nearest to the origin but for those that `skip` names.
  fn ship_but(g: &Generator, skip: &[ChunkPos]) -> GreatShip {
    g.great_ship_nearest(0, 0, skip).expect("a ship within reach")
  }

  /// The record of a level in which the site of `ship` is free and she is
  /// so many sixteenths of a tick into a stage of her voyage, if any.
  fn record(ship: &GreatShip, at: Option<(VoyageStage, u32)>) -> EndRecord {
    EndRecord {
      voyage: at.map(|(stage, clock)| Voyage {
        ship: ship.id(),
        stage,
        clock,
      }),
      sites: vec![(ship.id(), true)],
      harbour: Vec::new(),
    }
  }

  /// The point `up` blocks over the middle of the roof of `hull`.
  fn over(hull: &CellBox, up: f64) -> Vec3 {
    let middle = |a: usize| f64::from(hull.lo[a] + hull.hi[a] + 1) / 2.0;
    Vec3::new(middle(0), f64::from(hull.hi[1] + 1) + up, middle(2))
  }

  /// A place in the chunk that lies `away` chunks from `rect` toward `side`.
  fn aside(rect: &ChunkRect, side: Direction, away: i32) -> Vec3 {
    let (dx, _, dz) = side.offset();
    let mut at = rect.middle();
    match (dx, dz) {
      (1, _) => at.x = rect.hi.x + away,
      (-1, _) => at.x = rect.lo.x - away,
      (_, 1) => at.z = rect.hi.z + away,
      _ => at.z = rect.lo.z - away,
    }
    at.block(8, 70, 8).center()
  }

  #[test]
  fn r605_a_fleet_opens_with_the_ship_of_the_voyage_at_every_stage() {
    let g = generator(DimensionId::End);
    let ship = ship_but(&g, &[]);
    let route = g.ship_route(&ship);
    let deck = ship.dock_cell(ShipPlan::DECK_START).center();
    let open = |at: Option<(VoyageStage, u32)>| {
      Fleet::opened(&g, DimensionId::End, &record(&ship, at))
    };
    // At her pier nobody has to know her.
    let still = open(None);
    assert!(still.in_end && still.near.is_empty());
    assert_eq!(still.drift_of(deck), Drift::MOORED);
    let sailed = |ticks: f64| {
      let now = Drift::MOORED.now + route.at(ticks);
      Drift { prev: now, now }
    };
    let ticks = route.ticks();
    let quay = Drift::resting(route.end());
    for (stage, clock, drift) in [
      (VoyageStage::Waking, 0, Drift::MOORED),
      (VoyageStage::Waking, 539 * CLOCK_PER_TICK, Drift::MOORED),
      (VoyageStage::Sailing, 0, Drift::MOORED),
      (VoyageStage::Sailing, 1000 * CLOCK_PER_TICK, sailed(1000.0)),
      // Seven sixteenths of a tick, as a slow pace leaves the clock.
      (VoyageStage::Sailing, 1000 * CLOCK_PER_TICK + 7, sailed(1000.4375)),
      (VoyageStage::Sailing, ticks * CLOCK_PER_TICK, quay),
      (VoyageStage::Docked, 0, quay),
    ] {
      let mut fleet = open(Some((stage, clock)));
      assert_eq!(fleet.near.len(), 1, "{stage:?} {clock}");
      let near = &fleet.near[0];
      assert_eq!((near.id(), near.drift), (ship.id(), drift), "{stage:?}");
      assert!(near.open);
      assert_eq!(fleet.drift_of(deck), drift, "before the first tick");
      assert_eq!(fleet.to_land(deck), deck + drift.now);
      // The first tick finds her there still, and in range though the
      // player who is aboard her may be seen far from her pier.
      let end = record(&ship, Some((stage, clock)));
      fleet.gather(&g, &end, deck, REACH);
      fleet.follow(&end);
      assert_eq!(fleet.near[0].drift, drift, "{stage:?} {clock}");
      assert!(fleet.near[0].shown, "{stage:?} {clock}");
    }
  }

  #[test]
  fn r605_every_place_of_her_docks_has_the_drift_of_the_ship() {
    let g = generator(DimensionId::End);
    let ship = ship_but(&g, &[]);
    let clock = 1500 * CLOCK_PER_TICK;
    let mid_way = record(&ship, Some((VoyageStage::Sailing, clock)));
    let fleet = Fleet::opened(&g, DimensionId::End, &mid_way);
    let drift = fleet.near[0].drift;
    assert_ne!(drift, Drift::MOORED, "she is under way");
    let hull = ship.hull();
    // 9 blocks from her hull he is hers as much as 5.5 blocks from it, or
    // one who falls off would be taken back to her pier.
    for up in [0.0, 5.5, 9.0] {
      assert_eq!(fleet.drift_of(over(&hull, up)), drift, "{up} above her");
      let roof = over(&hull, -20.0);
      let bow = f64::from(hull.lo[0]) - up;
      let beside = Vec3::new(bow, roof.y, roof.z);
      assert_eq!(fleet.drift_of(beside), drift, "{up} beside her");
    }
    // In the land, also where she is seen, nothing drifts.
    let deck = ship.dock_cell(ShipPlan::DECK_START).center();
    assert_eq!(fleet.drift_of(deck + drift.now), Drift::NONE);
    assert_eq!(fleet.drift_of(Vec3::ZERO), Drift::NONE);
    // A place in the docks that no ship in range calls hers.
    let nobodys = deck + Vec3::new(20_000.0, 0.0, 0.0);
    assert_eq!(fleet.drift_of(nobodys), Drift::MOORED);
    let stays = fleet.crossing(nobodys, WIDTH);
    assert_eq!(stays, None, "what lies there stays");
  }

  #[test]
  fn r605_the_east_of_the_overworld_is_no_dock() {
    let g = generator(DimensionId::Overworld);
    let ship = ship_but(&generator(DimensionId::End), &[]);
    let end = record(&ship, Some((VoyageStage::Sailing, 16_000)));
    let mut fleet = Fleet::opened(&g, DimensionId::Overworld, &end);
    let deck = ship.dock_cell(ShipPlan::DECK_START).center();
    for at in [Vec3::new(3_000_000.5, 70.0, 0.5), deck] {
      fleet.gather(&g, &end, at, REACH);
      assert!(!fleet.in_end && fleet.near.is_empty());
      assert!(!fleet.holds(at) && fleet.aboard(at).is_none());
      assert_eq!(fleet.drift_of(at), Drift::NONE);
      assert_eq!(fleet.to_land(at), at);
      assert_eq!(fleet.own_space(at), at);
      assert_eq!(fleet.between(at, Vec3::ZERO, 1.0), at);
      assert_eq!(fleet.crossing(at, WIDTH), None);
    }
  }

  #[test]
  fn r605_a_body_goes_over_at_4_blocks_and_back_at_6_3() {
    let g = generator(DimensionId::End);
    let ship = ship_but(&g, &[]);
    let hull = ship.hull();
    let at = |ticks: u32| {
      record(&ship, Some((VoyageStage::Sailing, ticks * CLOCK_PER_TICK)))
    };
    let mut fleet = Fleet::opened(&g, DimensionId::End, &at(700));
    fleet.follow(&at(701));
    let Drift { prev, now } = fleet.near[0].drift;
    let route = g.ship_route(&ship);
    assert_eq!(prev, Drift::MOORED.now + route.at(700.0));
    assert_eq!(now, Drift::MOORED.now + route.at(701.0));
    assert_ne!(prev, now, "she is under way");
    // From the land, where she is seen, into the docks.
    let seen = |up: f64| over(&hull, up) + now;
    assert_eq!(fleet.crossing(seen(4.01), WIDTH), None);
    assert_eq!(fleet.crossing(seen(3.99), WIDTH), Some((-now, -prev)));
    assert_eq!(fleet.own_space(seen(4.01)), seen(4.01));
    let deck = fleet.own_space(seen(3.99));
    assert!((deck - over(&hull, 3.99)).length() < 1e-6, "at {deck:?}");
    // Between the two borders he stays in either space.
    for up in [0.0, 3.99, 4.01, 6.29] {
      let stays = fleet.crossing(over(&hull, up), WIDTH);
      assert_eq!(stays, None, "{up} aboard");
    }
    for up in [4.01, 6.29, 6.31] {
      assert_eq!(fleet.crossing(seen(up), WIDTH), None, "{up} in the land");
    }
    assert_eq!(fleet.crossing(over(&hull, 6.31), WIDTH), Some((now, prev)));
    // A thing goes when it leaves the last plank: one that is 0.25 wide
    // sooner than he does, and a boat later.
    let item = fleet.crossing(over(&hull, 6.13), 0.25);
    assert_eq!(item, Some((now, prev)));
    assert_eq!(fleet.crossing(over(&hull, 6.12), 0.25), None);
    assert_eq!(fleet.crossing(over(&hull, 6.6), 1.375), None);
    // Where she was at her pier there is nothing any more.
    let pier = ship.hull_at_pier();
    assert_eq!(fleet.crossing(over(&pier, 0.0), WIDTH), None);
  }

  #[test]
  fn r605_a_ship_whose_site_was_not_looked_through_takes_nobody_aboard() {
    let g = generator(DimensionId::End);
    let ship = ship_but(&g, &[]);
    let end = EndRecord::default();
    let mut fleet = Fleet::opened(&g, DimensionId::End, &end);
    let deck = ship.dock_cell(ShipPlan::DECK_START).center();
    fleet.gather(&g, &end, deck, REACH);
    let near = fleet.ship(ship.id()).expect("he is in her docks");
    assert!(near.shown && !near.open && !near.unseen.is_empty());
    let hull = ship.hull();
    let seen = over(&ship.hull_at_pier(), 0.0);
    assert_eq!(fleet.crossing(seen, WIDTH), None, "she has no air");
    // Who is aboard by a command can leave her all the same.
    let Drift { prev, now } = Drift::MOORED;
    assert_eq!(fleet.crossing(over(&hull, 6.31), WIDTH), Some((now, prev)));
  }

  #[test]
  fn r605_a_ship_comes_into_range_and_is_put_away_further_out() {
    let g = generator(DimensionId::End);
    let ship = ship_but(&g, &[]);
    let end = record(&ship, None);
    let mut fleet = Fleet::opened(&g, DimensionId::End, &end);
    // The side away from the pier, so that the hull is the nearer part.
    let side = ship.heading().rotate_cw();
    let shift = haiku_core::DOCKS_SHIFT / CHUNK_WIDTH;
    let docks = ship.chunks();
    let seen = ChunkRect {
      lo: ChunkPos::new(docks.lo.x - shift, docks.lo.z),
      hi: ChunkPos::new(docks.hi.x - shift, docks.hi.z),
    };
    for (away, near) in [
      (12, false),
      (10, false),
      (9, false),
      (8, true),
      (10, true),
      (11, false),
      (10, false),
      (8, true),
    ] {
      let at = aside(&seen, side, away);
      fleet.gather(&g, &end, at, REACH);
      let found = fleet.ship(ship.id());
      assert_eq!(found.is_some(), near, "{away} chunks away");
      assert!(found.is_none_or(|n| n.shown && n.open), "{away}");
    }
    // The same chunk again asks nobody, and the ships stay.
    let before = fleet.round;
    fleet.gather(&g, &end, aside(&seen, side, 8), REACH);
    assert_eq!(fleet.round, before);
    assert!(fleet.ship(ship.id()).is_some());
  }

  #[test]
  fn r605_a_refused_site_has_a_ship_for_nobody_but_one_aboard() {
    let g = generator(DimensionId::End);
    let ship = ship_but(&g, &[]);
    let mut end = EndRecord::default();
    let mut fleet = Fleet::opened(&g, DimensionId::End, &end);
    let pier = ship.mooring().center();
    fleet.gather(&g, &end, pier, REACH);
    let near = fleet.ship(ship.id()).expect("he stands on her pier");
    assert!(near.shown, "she is drawn until her site has its answer");
    end.sites.push((ship.id(), false));
    fleet.gather(&g, &end, pier, REACH);
    assert!(fleet.ship(ship.id()).is_none());
    let deck = ship.dock_cell(ShipPlan::DECK_START).center();
    fleet.gather(&g, &end, deck, REACH);
    let near = fleet.ship(ship.id()).expect("he is in her docks");
    assert!(near.shown && !near.open && near.unseen.is_empty());
  }

  #[test]
  fn r605_the_voyage_and_the_ship_he_is_aboard_come_before_any_distance() {
    let g = generator(DimensionId::End);
    let far = ship_but(&g, &[]);
    let here = ship_but(&g, &[far.id()]);
    let clock = 900 * CLOCK_PER_TICK;
    let end = record(&far, Some((VoyageStage::Sailing, clock)));
    let mut fleet = Fleet::opened(&g, DimensionId::End, &end);
    let deck = |s: &GreatShip| s.dock_cell(ShipPlan::DECK_START).center();
    fleet.gather(&g, &end, deck(&here), 0);
    let ids: Vec<ChunkPos> = fleet.near.iter().map(NearShip::id).collect();
    assert_eq!(ids[..2], [far.id(), here.id()]);
    // Each has her own drift, and a place of one is told to one aboard the
    // other as it is seen in the land.
    let sails = fleet.near[0].drift;
    assert_eq!(fleet.drift_of(deck(&far)), sails);
    assert_eq!(fleet.drift_of(deck(&here)), Drift::MOORED);
    let heard = fleet.between(deck(&far), deck(&here), 1.0);
    let want = deck(&far) + sails.now - Drift::MOORED.now;
    assert_eq!(heard, want);
    let same = fleet.between(deck(&far), deck(&far), 1.0);
    assert!((same - deck(&far)).length() < 1e-6, "nothing between them");
    // Under way she is heard where the frame between two ticks shows her.
    let step = Vec3::new(1.5, 0.0, 0.0);
    fleet.near[0].drift = sails.step(sails.now + step);
    let half_way = fleet.between(deck(&far), deck(&here), 0.5);
    assert!((half_way - want - step * 0.5).length() < 1e-6);
    fleet.near[0].drift = sails;
    // She is home, and simply out of range now.
    let home = record(&far, None);
    fleet.gather(&g, &home, deck(&here), 0);
    fleet.follow(&home);
    if let Some(near) = fleet.ship(far.id()) {
      assert_eq!(near.drift, Drift::MOORED);
    }
    assert!(fleet.aboard(deck(&here)).is_some_and(|n| n.shown));
  }

  /// A ship that comes in with this heading, some 3,000 blocks from the
  /// harbour.
  fn ship_heading(g: &Generator, heading: Direction) -> GreatShip {
    let (dx, _, dz) = heading.offset();
    let middle = g.harbour().centre();
    let (x, z) = (middle.x - 3_000 * dx, middle.z - 3_000 * dz);
    let ship = g.great_ship_nearest(x, z, &[]).expect("a ship");
    assert_eq!(ship.heading(), heading);
    ship
  }

  #[test]
  fn r642_one_hull_lies_at_each_quay_whatever_has_docked_there() {
    let g = generator(DimensionId::End);
    let own = g.great_ship(HARBOUR_SHIP).expect("the harbour's own");
    let quay = own.mooring().center();
    for heading in Direction::HORIZONTAL {
      let ship = ship_heading(&g, heading);
      let end = record(&ship, Some((VoyageStage::Docked, 0)));
      let mut fleet = Fleet::opened(&g, DimensionId::End, &end);
      fleet.gather(&g, &end, quay, REACH);
      let BlockPos { x, y, z } = g.ship_route(&ship).end();
      let docked = ship.hull_at_pier().shift(x, y, z);
      let meets = docked.intersects(&own.hull_at_pier());
      assert_eq!(meets, heading == Direction::East, "{heading:?}");
      let there = fleet.ship(own.id());
      assert_eq!(there.is_some(), !meets, "{heading:?}");
      // When that voyage is over she lies there as ever.
      let home = record(&ship, None);
      fleet.gather(&g, &home, quay, REACH);
      let near = fleet.ship(own.id()).expect("her quay is free");
      assert!(near.shown, "{heading:?}");
    }
  }

  #[test]
  fn r642_a_ship_far_from_the_quay_takes_it_from_nobody() {
    let g = generator(DimensionId::End);
    let own = g.great_ship(HARBOUR_SHIP).expect("the harbour's own");
    let quay = own.mooring().center();
    let ship = ship_heading(&g, Direction::East);
    let wait = g.ship_route(&ship).ticks() - ShipRoute::SLEEP_BEFORE_END;
    let wait = wait * CLOCK_PER_TICK;
    for (stage, clock, taken) in [
      (VoyageStage::Waking, 300 * CLOCK_PER_TICK, false),
      (VoyageStage::Sailing, 0, false),
      // Where she waits with nobody aboard.
      (VoyageStage::Sailing, wait, false),
      (VoyageStage::Sailing, wait + 1, true),
      (VoyageStage::Docked, 0, true),
    ] {
      let end = record(&ship, Some((stage, clock)));
      let mut fleet = Fleet::opened(&g, DimensionId::End, &end);
      fleet.gather(&g, &end, quay, REACH);
      let there = fleet.ship(own.id()).is_some();
      assert_eq!(there, !taken, "{stage:?} {clock}");
    }
    // Her own voyage takes it from nobody either.
    let away = record(&own, Some((VoyageStage::Sailing, 16_000)));
    let mut fleet = Fleet::opened(&g, DimensionId::End, &away);
    fleet.gather(&g, &away, quay, REACH);
    let near = fleet.ship(own.id()).expect("she is under way");
    assert!(near.open);
  }
}
