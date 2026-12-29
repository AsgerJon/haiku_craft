//! The ship that passes far out in the dream (docs/aether_design.md, 3.6;
//! R617). She is only seen: nobody boards her, she has no place in the
//! fleet, no wards and no air, and no creature is aboard.
//!
//! Her blocks lie in the docks of the dream (`GreatShip::dreamt`) and never
//! move, as those of the End ships do not. Where she is seen follows from
//! the tick of her round alone. Each tick that no loading screen covers
//! takes her on by one, so nobody misses her behind it.
//!
//! HER ROUND, in ticks. From `SEEN_FROM` on she sails from the moon in the
//! east to the glow in the west, past the end of the pier, and at `HORN_AT`
//! she blows her horn. At `GONE_FROM` a pause begins, in which her chunks
//! may go. From `KEPT_FROM` on they are loaded again, and at `ROUND_ENDS`
//! she is back at `SEEN_FROM`. A dream opens in the middle of it, at
//! `OPENS_AT`, when she is in full view.
//!
//! THE HAZE is full at 192 blocks, the 12 chunks that the dream draws, and
//! begins at 173. She enters and leaves the list of what is drawn where it
//! hides all of her, seen from the pier and from each of the islets. From
//! the pier the haze lets go of her at the tick 700, and has her back at
//! 3,300. The bell on the pier calls her from `LOST_FROM` on. Only one who
//! flies far out beside her sees her come from nowhere and go there.
//!
//! All figures are our own (APPROX, R617).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_core::{ChunkRect, DimensionId, Drift, ShipSight, Vec3};
use haiku_gen::{GreatShip, ShipPlan};

use super::{block_centre, Session};
use crate::near_ship::DOCK_RING;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The one switch of the ship (APPROX, R617). With `false` she is not made,
/// kept, shown or heard, and only the horn of `bell_in_aether` answers the
/// bell. She is the second thing to go when a frame takes too long, after
/// the upper clouds (`HAS_HEAPS` of the renderer).
const SAILS: bool = true;

/// The tick at which she enters the list of what is drawn: her bow is 230
/// blocks east of the pier then, and all of her more than 192 blocks from
/// who stands on the south-east islet (APPROX, R617: the design has 700,
/// when she is 158 blocks from there and would come in clear view).
const SEEN_FROM: u32 = 450;

/// The tick to which a ring of the bell takes her (APPROX, R617): 200 ticks
/// before her bow, 180 blocks east of the pier, comes out of the haze for
/// who rang it. In these 10 seconds her 144 chunks are loaded or made. She
/// is in the list at once, since only from the islets could he see her now.
const CALLED_TO: u32 = 500;

/// The tick at which her horn is heard, when her bow passes the pier
/// (APPROX, R617).
const HORN_AT: u32 = 1_600;

/// The tick of her round at which a dream opens: her bow is 60 blocks west
/// of the pier and her stern 100 east of it (APPROX, R617).
const OPENS_AT: u32 = 1_900;

/// The tick from which the bell calls her: her stern is 190 blocks west of
/// the pier then, and all of her in the haze for who stands anywhere on it
/// (APPROX, R617).
const LOST_FROM: u32 = 3_350;

/// The tick at which she leaves the list: her stern is 260 blocks west of
/// the pier then, and all of her more than 192 blocks from who stands on the
/// islets in the west and the south-west (APPROX, R617: the design has
/// 3,300, when she is 148 blocks from the latter and would go in clear
/// view).
const GONE_FROM: u32 = 3_700;

/// The tick from which her chunks are loaded again (APPROX, R617): 10
/// seconds before she comes, for 144 chunks that lie on the disk or are
/// made.
const KEPT_FROM: u32 = 5_250;

/// The tick that is `SEEN_FROM` again: a round has 5,000 ticks, as in the
/// design (APPROX, R617).
const ROUND_ENDS: u32 = 5_450;

/// How far east of the pier her bow would be at the tick 0, in blocks
/// (APPROX, R617). It lies at x 0 of the docks.
const BOW_FROM: f64 = 320.0;

/// Her speed, in blocks a tick: 4 a second (APPROX, R617).
const SPEED: f64 = 0.2;

/// How much higher she is seen than her blocks lie, in blocks (APPROX,
/// R617): her keel is at 183, in the sea of clouds, and her masts end at
/// 257.
const RISE: f64 = 100.0;

/// How far from the ear her horn sounds, in blocks (APPROX, R617): far out,
/// and yet heard, from her side.
const HORN_REACH: f64 = 12.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The ship of the dream, as the session keeps her from tick to tick (R617).
/// Runtime only: each dream opens with her at the same place.
#[derive(Debug)]
pub(super) struct FarShip {
  /// Whether there is a ship: `SAILS`.
  sails: bool,
  /// The tick of her round.
  tick: u32,
  /// Whether the last tick took her on, so that a frame has her between two
  /// places.
  moves: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Default for FarShip {
  fn default() -> FarShip {
    FarShip {
      sails: SAILS,
      tick: OPENS_AT,
      moves: false,
    }
  }
}

/// What is added to a place of her docks to get the place at which it is
/// seen at the tick `tick` of her round.
fn place_at(tick: u32) -> Vec3 {
  let along = BOW_FROM - SPEED * f64::from(tick);
  Drift::MOORED.now + Vec3::new(along, RISE, 0.0)
}

impl FarShip {
  /// Takes her on by one tick.
  fn go_on(&mut self) {
    self.tick += 1;
    if self.tick == ROUND_ENDS {
      self.tick = SEEN_FROM;
    }
    self.moves = true;
  }

  /// Brings her back to the haze in the east, when that in the west has
  /// taken her. A ship that is in view or on her way goes on as she does.
  fn answer(&mut self) {
    if (LOST_FROM..ROUND_ENDS).contains(&self.tick) {
      self.tick = CALLED_TO;
    }
  }

  /// Whether a frame draws her, in the haze or before it.
  fn is_seen(&self) -> bool {
    self.sails && (SEEN_FROM..GONE_FROM).contains(&self.tick)
  }

  /// Whether her chunks stay loaded: while she is drawn, and long enough
  /// before.
  fn is_kept(&self) -> bool {
    self.sails && !(GONE_FROM..KEPT_FROM).contains(&self.tick)
  }

  /// Where she is seen at the last tick and at this one. The place of the
  /// last tick is worked out by the way, so that she does not fly back
  /// through the sky at the beginning of a round.
  fn drift(&self) -> Drift {
    let now = place_at(self.tick);
    let prev = if self.moves {
      place_at(self.tick - 1)
    } else {
      now
    };
    Drift { prev, now }
  }
}

impl Session {
  /// Tick step, after that of the dream: takes the ship far out on by one
  /// tick, and blows her horn when she passes the pier (R617). Behind the
  /// loading screen she stands still, so that nobody misses her.
  pub(super) fn tick_far_ship(&mut self) {
    if self.dimension != DimensionId::Aether || !self.far_ship.sails {
      return;
    }
    if self.curtain {
      self.far_ship.moves = false;
      return;
    }
    self.far_ship.go_on();
    if self.far_ship.tick == HORN_AT {
      let heart = GreatShip::dreamt().dock_cell(ShipPlan::HEART);
      let seen = block_centre(heart) + self.far_ship.drift().now;
      self.play_sound(Sound::Horn, VoicePlace::Toward(seen, HORN_REACH));
    }
  }

  /// The bell on the pier is rung: when no ship is in view from there and
  /// none is on its way, she comes out of the haze in 200 ticks (R617).
  pub(super) fn call_far_ship(&mut self) {
    self.far_ship.answer();
  }

  /// The ship far out as a frame draws her; `None` outside of the dream, in
  /// the pause between two of her passes, and without `SAILS` (R617).
  pub(super) fn far_ship_sight(&self) -> Option<ShipSight> {
    if self.dimension != DimensionId::Aether || !self.far_ship.is_seen() {
      return None;
    }
    let ship = GreatShip::dreamt();
    Some(ShipSight {
      id: ship.id(),
      chunks: ship.chunks(),
      drift: self.far_ship.drift(),
    })
  }

  /// The chunks of the docks that stay loaded for her; `None` outside of the
  /// dream, in the greater part of the pause, and without `SAILS` (R617).
  ///
  /// They are kept from the first tick of a dream on, since the loading
  /// screen waits for the sections of a ship in view. The ring is that of an
  /// End ship (`DOCK_RING`): with one chunk less the ring round her hull
  /// would not become `Full` and so not be lit, and her stern, which lies
  /// right at the edge of a chunk, would be dark.
  pub(super) fn far_ship_chunks(&self) -> Option<ChunkRect> {
    if self.dimension != DimensionId::Aether || !self.far_ship.is_kept() {
      return None;
    }
    Some(GreatShip::dreamt().chunks().grown(DOCK_RING))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::Content;
  use haiku_core::BlockPos;
  use haiku_gen::AetherPlan;

  use super::super::block_feet;
  use super::super::stronghold_fixture::{
    open, run, run_until, scratch, stand,
  };
  use super::*;

  /// The ticks from one pass of her to the next.
  const ROUND: u32 = ROUND_ENDS - SEEN_FROM;

  /// From where the haze of 12 chunks hides everything, in blocks.
  const HIDDEN: f64 = 192.0;

  /// The ship as a dream opens with her, whatever `SAILS` says now.
  fn opened() -> FarShip {
    FarShip {
      sails: true,
      ..FarShip::default()
    }
  }

  /// The ship at the tick `tick` of her round.
  fn at(tick: u32) -> FarShip {
    FarShip {
      sails: true,
      tick,
      moves: true,
    }
  }

  /// The x of the forward side of her bow and that of the after side of her
  /// stern where the drift `by` has her.
  fn ends(by: Vec3) -> (f64, f64) {
    let hull = GreatShip::dreamt().hull();
    let (bow, stern) = (hull.lo[0], hull.hi[0] + 1);
    (f64::from(bow) + by.x, f64::from(stern) + by.x)
  }

  /// Whether `a` and `b` are the same but for the last digits, which 4
  /// million blocks out are a billionth of a block.
  fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
  }

  #[test]
  fn r617_her_way_is_that_of_the_design() {
    // Worked out by hand: 320 less a fifth of the tick, and 160 blocks more
    // for the stern.
    for (tick, bow, stern) in [
      (SEEN_FROM, 230.0, 390.0),
      (CALLED_TO, 220.0, 380.0),
      (700, 180.0, 340.0),
      (HORN_AT, 0.0, 160.0),
      (OPENS_AT, -60.0, 100.0),
      (3_300, -340.0, -180.0),
      (LOST_FROM, -350.0, -190.0),
      (GONE_FROM, -420.0, -260.0),
    ] {
      let found = ends(place_at(tick));
      assert!(same(found.0, bow), "the bow at {tick}: {found:?}");
      assert!(same(found.1, stern), "the stern at {tick}: {found:?}");
    }
    assert_eq!(ROUND, 5_000);
    let hull = GreatShip::dreamt().hull();
    let by = place_at(HORN_AT);
    assert_eq!(f64::from(hull.lo[1]) + by.y, 183.0, "her keel");
    assert_eq!(f64::from(hull.hi[1]) + by.y, 257.0, "her masts");
    // She passes south of the pier, whose last row is that of z 73.
    assert_eq!((hull.lo[2], hull.hi[2], by.z), (130, 162, 0.0));
  }

  #[test]
  fn r617_she_moves_a_fifth_of_a_block_and_never_flies_back() {
    let mut ship = opened();
    assert_eq!(ship.drift().speed(), Vec3::ZERO, "nothing has moved yet");
    for _ in 0..ROUND + 10 {
      ship.go_on();
      let speed = ship.drift().speed();
      assert!(same(speed.x, -SPEED), "{speed:?} at {}", ship.tick);
      assert_eq!((speed.y, speed.z), (0.0, 0.0));
    }
  }

  #[test]
  fn r617_her_chunks_are_kept_200_ticks_before_she_comes() {
    let mut ship = opened();
    assert!(ship.is_seen() && ship.is_kept(), "from the first tick on");
    // The ticks in which her chunks were kept, up to the last one.
    let mut kept = 0;
    let mut comings = 0;
    for _ in 0..3 * ROUND {
      let was_seen = ship.is_seen();
      ship.go_on();
      if ship.is_seen() && !was_seen {
        assert_eq!(kept, 200);
        comings += 1;
      }
      assert!(ship.is_kept() || !ship.is_seen(), "at {}", ship.tick);
      kept = if ship.is_kept() { kept + 1 } else { 0 };
    }
    assert_eq!(comings, 3, "once in each round");
  }

  #[test]
  fn r617_a_ring_in_the_pause_brings_her_and_no_other_changes_a_thing() {
    for tick in [LOST_FROM, GONE_FROM, 4_000, KEPT_FROM, ROUND_ENDS - 1] {
      let mut ship = at(tick);
      ship.answer();
      let bow = ends(ship.drift().now).0;
      assert!(same(bow, 220.0), "{bow} after a ring at {tick}");
      for _ in 0..200 {
        assert!(ship.is_kept() && ship.is_seen(), "at {}", ship.tick);
        ship.go_on();
      }
      let bow = ends(ship.drift().now).0;
      assert!(same(bow, 180.0), "{bow} when the haze lets go of her");
    }
    for tick in [SEEN_FROM, CALLED_TO, OPENS_AT, LOST_FROM - 1] {
      let mut ship = at(tick);
      ship.answer();
      assert_eq!(ship.tick, tick);
    }
  }

  #[test]
  fn r617_the_haze_hides_her_from_every_place_as_she_comes_and_goes() {
    let c = Content::get();
    let ship = GreatShip::dreamt();
    // All cells of her, those of the sails too, which are bare in the plan.
    let cells: Vec<Vec3> = ship
      .chunks()
      .positions()
      .flat_map(|chunk| ship.cells_in(chunk, c))
      .map(|(at, _, _)| block_centre(at))
      .collect();
    assert!(cells.len() > 30_000, "only {} cells", cells.len());
    // How near she comes, as the haze measures it: over the ground, since
    // she is never more than 192 blocks higher or lower.
    let nearest = |eye: (f64, f64), tick: u32| {
      let by = place_at(tick) - Vec3::new(eye.0, 0.0, eye.1);
      let away = cells.iter().map(|&at| (at + by).horizontal_length());
      away.fold(f64::INFINITY, f64::min)
    };
    let pier = (0.5, 73.5);
    // The end of the pier, and the outer rims of the islets of the design
    // (3.2) in the south-east, the north-east, the south-west and the west.
    let places =
      [pier, (53.0, 54.5), (69.0, -33.5), (-65.0, 44.5), (-97.0, 0.5)];
    for eye in places {
      for tick in [SEEN_FROM, GONE_FROM - 1] {
        let away = nearest(eye, tick);
        assert!(away > HIDDEN, "{away} blocks from {eye:?} at {tick}");
      }
    }
    // Who rings sees nothing of the way that she jumps.
    for eye in [(-2.9, 73.9), (3.9, 73.9), (-2.9, 33.1)] {
      for tick in [LOST_FROM, CALLED_TO] {
        let away = nearest(eye, tick);
        assert!(away > HIDDEN, "{away} blocks from {eye:?} at {tick}");
      }
    }
    let soon = nearest(pier, CALLED_TO + 240);
    assert!(soon < HIDDEN, "{soon} blocks: she keeps him waiting");
    assert!(nearest(pier, OPENS_AT) < 60.0, "she passes near the pier");
  }

  /// A session in the dream with no chunk loaded and with a ship, whatever
  /// `SAILS` says now. Nothing loads before the first tick.
  fn dreaming(dir: &Path) -> Session {
    let mut session = open(dir);
    assert_eq!(session.far_ship_sight(), None, "not in the land");
    assert_eq!(session.far_ship_chunks(), None);
    session
      .switch_dimension(DimensionId::Aether)
      .expect("the dream opens");
    session.far_ship.sails = true;
    session
  }

  #[test]
  fn r617_a_dream_opens_with_her_in_view_awake_and_beyond_reach() {
    let dir = scratch("r617_far_ship");
    let mut session = dreaming(&dir);
    let sights = session.ship_sights();
    let [sight] = sights[..] else {
      panic!("one ship is in view, not {sights:?}");
    };
    let (bow, stern) = ends(sight.drift.now);
    assert!(same(bow, -60.0) && same(stern, 100.0), "{bow} to {stern}");
    let docks = sight.chunks.grown(DOCK_RING);
    assert_eq!(session.kept_rects(), [docks]);
    assert!(session.fleet.near.is_empty(), "she is none of the fleet");
    // She waits behind the loading screen for as long as it takes.
    session.curtain = true;
    let feet = block_feet(AetherPlan.bedside());
    let lit = sight.chunks.grown(1);
    run_until(&mut session, "her chunks", Some(feet), |s| {
      lit.positions().all(|pos| s.is_full(pos))
    });
    assert_eq!(session.ship_sights(), [sight], "she stood still");
    let c = Content::get();
    let ship = GreatShip::dreamt();
    for change in ShipPlan::get().changes() {
      let at = ship.dock_cell(change.cell);
      let awake = ship.change_state(change, true, c);
      assert_eq!(session.world.block(at), Some(awake), "{change:?}");
      assert!(!session.world.is_warded(at), "{at:?}");
    }
    let aboard = |at: &BlockPos| docks.contains(at.chunk());
    let stocks = session.block_entities.positions();
    assert!(!stocks.iter().any(aboard), "her chests are bare");
    for id in session.entities.ids() {
      let body = &session.entities.get(id).expect("it is listed").body;
      assert!(!aboard(&BlockPos::containing(body.pos)), "{id:?}");
    }
    let ticking = session.ticking_chunks();
    assert!(!ticking.iter().any(|pos| docks.contains(*pos)), "no ticks");
    // The screen goes, and so does she.
    session.curtain = false;
    run(&mut session, 1);
    let sight = session.far_ship_sight().expect("she is in view");
    assert!(same(ends(sight.drift.prev).0, -60.0), "{sight:?}");
    assert!(same(sight.drift.speed().x, -SPEED), "{sight:?}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r617_her_chunks_go_in_the_pause_and_every_dream_begins_anew() {
    let dir = scratch("r617_pause");
    let mut session = dreaming(&dir);
    session.far_ship = at(GONE_FROM - 1);
    assert_eq!(session.kept_rects().len(), 1);
    session.tick_far_ship();
    assert!(session.kept_rects().is_empty(), "the pause has begun");
    assert!(session.ship_sights().is_empty());
    session.call_far_ship();
    assert_eq!(session.kept_rects().len(), 1, "she was called");
    let sight = session.far_ship_sight().expect("she is on her way");
    assert!(same(ends(sight.drift.now).0, 220.0), "{sight:?}");
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("he wakes");
    session.tick_far_ship();
    assert!(session.kept_rects().is_empty() && !session.far_ship.moves);
    session
      .switch_dimension(DimensionId::Aether)
      .expect("he dreams again");
    assert_eq!(session.far_ship.tick, OPENS_AT);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r617_her_horn_sounds_as_her_bow_passes_the_pier() {
    let dir = scratch("r617_horn");
    let mut session = dreaming(&dir);
    session.far_ship = at(HORN_AT - 2);
    let mut heard = Vec::new();
    for _ in 0..4 {
      let before = session.sound_count;
      session.tick_far_ship();
      heard.push(session.sound_count - before);
    }
    assert_eq!(heard, [0, 1, 0, 0]);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r617_without_sails_only_the_horn_answers_the_bell() {
    let dir = scratch("r617_no_sails");
    let mut session = dreaming(&dir);
    // At the bell, outside of the house, where no fire crackles.
    stand(&mut session, Vec3::new(0.5, 204.0, 71.5));
    for tick in [OPENS_AT, HORN_AT - 1, GONE_FROM, KEPT_FROM] {
      session.far_ship = FarShip {
        sails: false,
        ..at(tick)
      };
      session.call_far_ship();
      session.tick_far_ship();
      assert!(session.kept_rects().is_empty(), "no chunk is kept: {tick}");
      assert!(session.ship_sights().is_empty(), "nothing is seen: {tick}");
    }
    let before = session.sound_count;
    session.bell_in_aether();
    for _ in 0..100 {
      session.tick_aether();
      session.tick_far_ship();
    }
    assert_eq!(session.sound_count, before + 1, "the horn");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
