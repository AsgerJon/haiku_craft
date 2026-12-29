//! The End ships in the session: which of them are in range, which land
//! stays loaded for them, and who goes over between the land and their
//! docks (docs/end_ship_design.md, 4, 7.11 and 8; R605).
//!
//! `tick_ship` runs before anything of the tick moves and `cross_airs` after
//! all that moves a body, each once in every tick, in this order. So a body
//! and the ship under it are always asked about at the same drift.
//!
//! What belongs to a ship at rest, her site, her pier and her wards, is in
//! `moorings.rs`, the voyage of the one that is away in `sailing.rs`, and
//! what the rest of the game asks in `ship_view.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, ChunkPos, ChunkRect, EntityId, Vec3};
use haiku_mobs::EntityKind;
use haiku_player::Body;
use haiku_world::FluidMode;

use super::{Session, RESPAWN_KEEP_RING};
use crate::near_ship::{NearShip, DOCK_RING};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The rings of chunks that a chunk needs round it to become `Full`: its
/// neighbours are decorated, and theirs are loaded.
pub(super) const FULL_RINGS: i32 = 2;

/// The width of a player on his feet, in blocks (L3932): whatever his pose,
/// he is let go of a ship 6.3 blocks from her hull box.
const PLAYER_WIDTH: f64 = 0.6;

/// How far before a face a flyer is held that would have met it, in blocks
/// (APPROX, R605): its next step begins outside the block.
const FLYER_GAP: f64 = 0.001;

/// How far the plank of a ship under way may be over the feet of a body that
/// goes aboard for it to be set upon the plank, in blocks (APPROX, R605): a
/// step of a walker.
const PLANK_STEP: f64 = 0.6;

/// How deep under a body its floor may lie for it to wait there until the
/// plank is low enough, in blocks (APPROX, R605): a jump, which rises 1.495
/// blocks by the gravity of the End (R626).
const FLOOR_REACH: f64 = 1.55;

/// Less than this far inside a block a body only touches it, in blocks
/// (APPROX, R605).
const TOUCH: f64 = 1.0e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: brings the End ships up to this tick (R605). It finds those
  /// in range, lets the voyage go on and follows it with their drift, looks
  /// through the sites that are new, guards the ships and their piers,
  /// writes the piers and the stones of the road, keeps the look of each
  /// ship, plays the awakening and the journey, and moves the wing gates
  /// (R632).
  ///
  /// Outside the End it only lets the hum die away.
  pub(super) fn tick_ship(&mut self) {
    if self.fleet.in_end {
      // The sleep docks her at the end of a tick (R604), and her drift is
      // still that of mid voyage then. Whether she is in range is asked
      // about the quay, or her voyage would end there and then.
      self.fleet.settle(&self.level.end);
      let (at, reach) = (self.player.body.pos, self.load_radius());
      self.fleet.gather(&self.generator, &self.level.end, at, reach);
      self.tick_voyage();
      self.fleet.follow(&self.level.end);
      // The creatures of the land go by where he is seen, or all of them
      // would be too far away from one who is aboard (R602).
      let seen = self.in_docks().then(|| self.place());
      self.entities.set_viewer(seen);
      self.look_through_a_site();
      self.guard_ships();
      self.keep_piers();
      self.keep_first_stones();
      self.keep_road();
      self.keep_looks();
    }
    self.play_voyage();
    // R632: before anybody moves, so that a gate is free for one whom it saw
    // come in the tick before.
    self.tick_gates();
  }

  /// Tick step: takes every thing, and the player, over into the other space
  /// whose place in this tick asks for it (`Fleet::crossing`; R605).
  /// Creatures never go over.
  ///
  /// Who sits in a boat goes with it, by its place and in the same tick, or
  /// he would be taken out of it. A thing waits until the chunk that it
  /// comes to is loaded, since an unloaded one would not keep it. One that
  /// flies meets the blocks of its new space on this very step
  /// (`hold_flyer`), and all else that goes aboard finds the plank under it
  /// (`onto_plank`). The player is held in the docks until his deck is there
  /// (`awaits_deck`). While a trip waits for its landing he stays where he
  /// is.
  pub(super) fn cross_airs(&mut self) {
    if self.fleet.near.is_empty() {
      return;
    }
    let boat = self
      .player
      .vehicle
      .filter(|id| self.entities.get(*id).is_some());
    let mut over = None;
    for (id, feet) in self.entities.things() {
      let thing = self.entities.get(id).expect("it was listed just now");
      let body = &thing.body;
      let Some(way) = self.fleet.crossing(feet, body.params.width) else {
        continue;
      };
      let ridden = boat == Some(id);
      let to = BlockPos::containing(feet + way.0).chunk();
      if !ridden && !self.is_loaded(to) {
        continue;
      }
      // A cloud passes through blocks.
      let stands = !flies(&thing.kind)
        && !matches!(thing.kind, EntityKind::EffectCloud(_));
      let way = if stands {
        self.onto_plank(body, way)
      } else {
        Some(way)
      };
      let Some((now, prev)) = way else {
        continue;
      };
      self.entities.cross(id, now, prev);
      self.hold_flyer(id);
      if ridden {
        over = Some((now, prev));
      }
    }
    if boat.is_none() && self.arrival.is_none() {
      let body = &self.player.body;
      let way = self.fleet.crossing(body.pos, PLAYER_WIDTH);
      over = way.and_then(|way| self.onto_plank(body, way));
    }
    if let Some((now, prev)) = over {
      self.player.cross(now, prev);
      // The block under the crosshair was one of the other space.
      self.target = None;
    }
  }

  /// `way`, which is what `body` adds to its places as it goes over
  /// (`Fleet::crossing`), with what lifts it onto the plank of the ship;
  /// `None` when it has to wait in the land (R605).
  ///
  /// At rest the gangway is level with the pier. But she rises and slides
  /// aside as she lets go, and comes to the quay in the same way backwards,
  /// so who goes aboard in those ticks may come a little way into the plank.
  /// No sweep stops a box that is inside a block already: he would sink
  /// through the plank into the void. So he is set upon it as by a step. The
  /// lift is in both places, so it gives him no speed.
  ///
  /// When the plank is higher over his feet than a step, or no room is over
  /// it, he waits while the land has a floor for him, and asks again in the
  /// next tick. One without a floor goes over as he is, since what comes
  /// from the air must meet her wall. Land that is not loaded counts as
  /// solid (R27), so nobody has room in it.
  fn onto_plank(
    &self,
    body: &Body,
    way: (Vec3, Vec3),
  ) -> Option<(Vec3, Vec3)> {
    if self.fleet.holds(body.pos) {
      return Some(way);
    }
    let (now, prev) = way;
    let there = body.aabb().offset(now).inflate(-TOUCH, -TOUCH, -TOUCH);
    let met = self.world.collisions(there);
    let tops = met.iter().map(|part| part.max.y);
    let Some(top) = tops.reduce(f64::max) else {
      return Some(way);
    };
    let rise = top + TOUCH - there.min.y;
    let up = Vec3::new(0.0, rise, 0.0);
    let room = there.offset(up);
    if rise <= PLANK_STEP && self.world.collisions(room).is_empty() {
      return Some((now + up, prev + up));
    }
    let under = Vec3::new(0.0, -FLOOR_REACH, 0.0);
    let floor = self.world.collisions(body.aabb().expand_towards(under));
    floor.is_empty().then_some(way)
  }

  /// Sets the thing `id`, which has just gone over, back before the block
  /// that lies across its last step in the space it has come to, so that its
  /// next step meets it (R605).
  ///
  /// An arrow, a pearl and whatever else is thrown look for blocks along
  /// the way of a tick, up to 3 blocks long, and only in the space that they
  /// are in. A pearl that comes down beyond the end of the gangway is inside
  /// the floor of the pier, or under it, when it goes over, and a ray that
  /// begins in a block does not meet it: the player would follow the pearl
  /// into the void. Everything else moves down before it moves on, over a
  /// floor that is there in both spaces, and `onto_plank` sees to it that it
  /// is not inside that floor.
  ///
  /// # Panics
  ///
  /// When `id` is not live.
  fn hold_flyer(&mut self, id: EntityId) {
    let thing = self.entities.get_mut(id).expect("it has just gone over");
    let by_ray = flies(&thing.kind);
    let body = &mut thing.body;
    let way = body.pos - body.prev_pos;
    // One that is stuck in a block has gone no way.
    if !by_ray || way.length() <= FLYER_GAP {
      return;
    }
    let to = body.aabb().center();
    let met = self.world.raycast(to - way, to, FluidMode::Ignore);
    if let Some(hit) = met {
      let before = hit.point - way.normalized() * FLYER_GAP;
      body.pos = body.pos + (before - to);
    }
  }

  /// Whether the player's own place is one of the docks (R605).
  pub(super) fn in_docks(&self) -> bool {
    self.fleet.holds(self.player.body.pos)
  }

  /// The chunk of the land that the player is seen in: his own, or for one
  /// aboard an End ship the one that he sails over (`Session::place`;
  /// R605). The load radius and the simulation distance lie round it.
  pub(super) fn land_chunk(&self) -> ChunkPos {
    BlockPos::containing(self.place()).chunk()
  }

  /// What stays loaded besides the land in the load radius, whatever the
  /// distance (R605): the land that a waiting respawn leads to (R166), the
  /// docks of each ship in range, the land of a site that is still to be
  /// looked through, and the docks round a player who is in them. The last
  /// holds in the first tick of a session too, before any ship is known. In
  /// the dream they are the docks of the ship that passes far out (R617).
  /// The story of the dragon has land of its own in the End (R640).
  pub(super) fn kept_rects(&self) -> Vec<ChunkRect> {
    let mut out: Vec<ChunkRect> = Vec::new();
    if self.pending_respawn {
      let homes = self.respawn_centres().into_iter();
      out.extend(homes.map(|c| ChunkRect::around(c, RESPAWN_KEEP_RING)));
    }
    if !self.fleet.in_end {
      out.extend(self.far_ship_chunks());
      return out;
    }
    out.extend(self.shown_docks());
    let sites = self.fleet.near.iter().filter(|n| !n.unseen.is_empty());
    out.extend(sites.map(|near| near.site_chunks().grown(FULL_RINGS)));
    // R640: what the story of the dragon needs before he sees it.
    out.extend(self.story_rects());
    if self.in_docks() {
      // Not listed when the docks of his ship hold it, so that a walk
      // aboard does not work out the land anew.
      let ring = ChunkRect::around(self.player_chunk(), DOCK_RING);
      let holds =
        |rect: &ChunkRect| rect.contains(ring.lo) && rect.contains(ring.hi);
      if !out.iter().any(holds) {
        out.push(ring);
      }
    }
    out
  }

  /// The docks of the ships in range, with the ring that stays loaded.
  pub(super) fn shown_docks(&self) -> impl Iterator<Item = ChunkRect> + '_ {
    let shown = self.fleet.near.iter().filter(|near| near.shown);
    shown.map(NearShip::docks)
  }

  /// The part of the docks of the ships in range that ticks: the chunks of
  /// each hull and one more ring. The rings beyond it are loaded and do not
  /// become `Full`.
  pub(super) fn ticking_docks(
    &self,
  ) -> impl Iterator<Item = ChunkRect> + '_ {
    let shown = self.fleet.near.iter().filter(|near| near.shown);
    shown.map(|near| near.ship.chunks().grown(1))
  }

  /// Adds those chunks of `ticking_docks` to `list` that `wanted` picks,
  /// each once and sorted as `World::chunk_positions` sorts them.
  pub(super) fn add_docks(
    &self,
    list: &mut Vec<ChunkPos>,
    wanted: impl Fn(ChunkPos) -> bool,
  ) {
    let mut docks: Vec<ChunkPos> = self
      .ticking_docks()
      .flat_map(|rect| rect.positions())
      .filter(|pos| wanted(*pos))
      .collect();
    docks.sort_unstable();
    docks.dedup();
    list.extend(docks);
  }
}

/// Whether a thing of this kind looks for blocks along its way only, and
/// goes through one that it is inside of.
fn flies(kind: &EntityKind) -> bool {
  matches!(
    kind,
    EntityKind::Arrow(_) | EntityKind::EnderPearl(_) | EntityKind::Thrown(_)
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::{Content, ItemKind, MobKind, WoodType};
  use haiku_core::{DimensionId, Drift};
  use haiku_gen::GreatShip;
  use haiku_items::ItemStack;
  use haiku_mobs::SpawnReason;
  use haiku_player::PlayerInput;

  use super::super::block_feet;
  use super::super::ship_cmd::yaw_to;
  use super::super::stronghold_fixture::{
    docks_full, open, reopen, run, run_until, scratch, stand,
  };
  use super::*;
  use crate::land_order::square;

  /// The most ticks that one way over the pier may take. It is 47 blocks at
  /// 0.216 blocks a tick.
  const WALK_TICKS: u32 = 600;

  /// A session in the End without creatures, and the ship nearest to the
  /// origin. The player stands at her mooring, her site is open, and her
  /// docks and her pier are there.
  fn at_the_pier(dir: &Path) -> (Session, GreatShip) {
    let mut session = open(dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    session.world.rules.spawn_mobs = false;
    let ship = session
      .generator
      .great_ship_nearest(0, 0, &[])
      .expect("a ship within reach");
    let start = block_feet(ship.mooring());
    run_until(&mut session, "the pier", Some(start), |s| {
      let open = |n: &NearShip| n.id() == ship.id() && n.open && n.shown;
      s.fleet.near.iter().any(open)
        && docks_full(s)
        && s.ring_full(s.land_chunk(), 2)
    });
    stand(&mut session, start);
    (session, ship)
  }

  /// The row of the plan of `ship` at which the land place `at` lies: -44 at
  /// the outer edge of her pier, 0 at her rail.
  fn row(ship: &GreatShip, at: Vec3) -> f64 {
    let (sx, _, sz) = ship.heading().rotate_cw().offset();
    let from = at - ship.mooring().center();
    from.x * f64::from(sx) + from.z * f64::from(sz) + 0.5 - 44.0
  }

  /// Walks the player with the forward key alone from the row he stands in
  /// to the row `goal`, and checks in every tick that he neither falls nor
  /// jumps on the screen. Returns the rows between which he went over into
  /// the other space, each with the row of the tick before.
  fn walk(
    session: &mut Session,
    ship: &GreatShip,
    goal: f64,
  ) -> Vec<(f64, f64)> {
    let feet = session.player.body.pos;
    stand(session, feet);
    let floor = f64::from(ship.mooring().y);
    let mut last = session.place();
    let out = goal > row(ship, last);
    let side = ship.heading().rotate_cw();
    let side = if out { side } else { side.opposite() };
    let ahead = if out { 1.0 } else { -1.0 };
    let input = PlayerInput {
      forward: 1.0,
      yaw: yaw_to(side),
      ..PlayerInput::default()
    };
    let mut changes = Vec::new();
    let mut in_air = 0;
    for _ in 0..WALK_TICKS {
      if (goal - row(ship, last)) * ahead <= 0.0 {
        return changes;
      }
      let own = session.in_docks();
      session.tick(&input).expect("ticks");
      let body = &session.player.body;
      let now = session.place();
      assert!((now.y - floor).abs() < 1e-6, "he fell to {now:?}");
      in_air += u32::from(!body.on_ground);
      assert!(in_air < 5, "he left the ground at {now:?}");
      // The next frame begins where the last one ended.
      let begins = body.prev_pos + session.eye_drift().prev;
      assert!((begins - last).length() < 1e-6, "{last:?} to {begins:?}");
      let step = (row(ship, now) - row(ship, last)) * ahead;
      assert!((-1e-6..0.5).contains(&step), "a step of {step} to {now:?}");
      if session.in_docks() != own {
        changes.push((row(ship, last), row(ship, now)));
      }
      last = now;
    }
    panic!("he got to row {} and no further", row(ship, last));
  }

  #[test]
  fn r605_the_forward_key_leads_from_the_island_aboard_and_back() {
    let dir = scratch("r605_walk");
    let (mut session, ship) = at_the_pier(&dir);
    assert_eq!(session.aboard(), None);
    assert_eq!(session.eye_drift(), Drift::NONE);
    let sights = session.ship_sights();
    let seen = sights.iter().find(|sight| sight.id == ship.id());
    assert_eq!(seen.map(|sight| sight.drift), Some(Drift::MOORED));
    assert!(seen.is_some_and(|sight| sight.chunks == ship.chunks()));
    let aboard = walk(&mut session, &ship, 3.0);
    // Once, as his feet pass the last row of the pier of the land.
    let [(before, after)] = aboard[..] else {
      panic!("he changed over at {aboard:?}");
    };
    assert!(before < -4.0 && after >= -4.0, "{before} to {after}");
    assert_eq!(session.aboard(), Some(ship.id()));
    assert_eq!(session.eye_drift(), Drift::MOORED);
    let feet = BlockPos::containing(session.player.body.pos);
    assert_eq!(ship.plan_cell(feet), Some([36, 21, 3]));
    // No creature may appear round one who is aboard, and what ticks is the
    // land that he sees and the ship.
    assert!(session.spawnable_chunks().is_empty());
    let ticking = session.ticking_chunks();
    assert!(ticking.contains(&session.land_chunk()));
    assert!(ticking.contains(&session.player_chunk()));
    let mut sorted = ticking.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(ticking, sorted, "each once and in order");
    let live = session.live_chunks();
    assert!(ticking.iter().all(|pos| live.contains(pos)));
    // And back, over the end of the gangway.
    let ashore = walk(&mut session, &ship, -43.0);
    let [(before, after)] = ashore[..] else {
      panic!("he changed over at {ashore:?}");
    };
    assert!(before >= -6.3 && after < -6.3, "{before} to {after}");
    assert_eq!(session.aboard(), None);
    assert!(!session.in_docks());
    session.close().expect("closes");
  }

  /// The feet of the one boat and of the one item of `session`.
  ///
  /// # Panics
  ///
  /// When there is not one of each.
  fn boat_and_item(session: &Session) -> [Vec3; 2] {
    let (mut boats, mut items) = (Vec::new(), Vec::new());
    for id in session.entities.ids() {
      let entity = session.entities.get(id).expect("its id was listed");
      match &entity.kind {
        EntityKind::Boat(_) => boats.push(entity.body.pos),
        EntityKind::Item(_) => items.push(entity.body.pos),
        _ => {}
      }
    }
    assert_eq!((boats.len(), items.len()), (1, 1), "one of each");
    [boats[0], items[0]]
  }

  #[test]
  fn r605_who_is_on_the_gangway_stays_there_when_the_land_comes_late() {
    let dir = scratch("r605_late_land");
    let (mut session, ship) = at_the_pier(&dir);
    let c = Content::get();
    // On the row -2 of the plan: the player, a boat and an item.
    let on = |x: i32| block_feet(ship.dock_cell([x, 21, -2]));
    stand(&mut session, on(36));
    session.entities.set_boat(WoodType::Oak, on(38), 0.0);
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    session.entities.throw_item(stick, on(34), Vec3::ZERO, None);
    run(&mut session, 20);
    let feet = session.player.body.pos;
    assert!((feet - on(36)).length() < 1e-6, "he stands at {feet:?}");
    let things = boat_and_item(&session);
    let (land, place) = (session.land_chunk(), session.place());
    session.close().expect("closes");
    // The world opens again, and no land comes for 20 ticks.
    let mut again = reopen(&dir);
    assert!(again.fleet.in_end, "he was saved in the End");
    assert_eq!(again.player.body.pos, feet);
    assert_eq!(again.place(), place, "before the first tick");
    assert_eq!(again.land_chunk(), land);
    let round: Vec<ChunkPos> = square(land, again.load_radius()).collect();
    again.pending.extend(round.iter().copied());
    let check = |session: &Session, tick: u32| {
      let body = &session.player.body;
      assert!((body.pos - feet).length() < 1e-6, "tick {tick}");
      assert_eq!(session.aboard(), Some(ship.id()), "tick {tick}");
      assert_eq!(session.land_chunk(), land, "tick {tick}");
      for (now, was) in boat_and_item(session).into_iter().zip(things) {
        assert!((now - was).length() < 1e-3, "{was:?} to {now:?}, {tick}");
      }
    };
    for tick in 0..20 {
      run(&mut again, 1);
      assert!(again.world.chunk(land).is_none(), "the land is not there");
      check(&again, tick);
    }
    assert!(docks_full(&again), "the docks do not wait for the land");
    // Now it comes, and nothing moves.
    for pos in &round {
      again.pending.remove(pos);
    }
    again.work.view = None;
    run_until(&mut again, "the land", None, |s| s.ring_full(land, 2));
    for tick in 20..40 {
      run(&mut again, 1);
      check(&again, tick);
    }
    again.close().expect("closes");
  }

  #[test]
  fn r605_things_go_over_by_their_place_and_a_boat_with_its_rider() {
    let dir = scratch("r605_things");
    let (mut session, ship) = at_the_pier(&dir);
    let c = Content::get();
    let stick = || ItemStack::of(ItemKind::Stick, 1, c);
    let on = |x: i32, z: i32| block_feet(ship.land_cell([x, 21, z]));
    let aboard = |x: i32, z: i32| block_feet(ship.dock_cell([x, 21, z]));
    // The middle of row -4 is 3.5 blocks from the hull, that of row -5 is
    // 4.5 and that of row -7 is 6.5. In the docks nothing lies under row
    // -7, so what leaves her comes from above.
    let store = &mut session.entities;
    let near = store.throw_item(stick(), on(34, -4), Vec3::ZERO, None);
    let stays = store.throw_item(stick(), on(35, -5), Vec3::ZERO, None);
    let above = aboard(34, -7) + Vec3::new(0.0, 0.5, 0.0);
    let leaves = store.throw_item(stick(), above, Vec3::ZERO, None);
    let kept = store.throw_item(stick(), aboard(35, -5), Vec3::ZERO, None);
    let boat = store.set_boat(WoodType::Oak, on(38, -4), 0.0);
    assert!(store.board(boat, &mut session.player), "he sits in it");
    let pig = session
      .entities
      .summon(
        MobKind::Pig,
        on(36, -4),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the pier is free");
    let docked = |session: &Session, id: EntityId| {
      let entity = session.entities.get(id).expect("it is there");
      session.fleet.holds(entity.body.pos)
    };
    let floor = f64::from(ship.mooring().y);
    for tick in 0..10 {
      run(&mut session, 1);
      assert!(docked(&session, near), "row -4 goes aboard, {tick}");
      assert!(!docked(&session, stays), "row -5 of the pier stays, {tick}");
      assert!(!docked(&session, leaves), "row -7 goes ashore, {tick}");
      assert!(docked(&session, kept), "row -5 of the gangway, {tick}");
      assert!(!docked(&session, pig), "a creature never goes, {tick}");
      assert!(docked(&session, boat) && session.in_docks(), "{tick}");
      assert_eq!(session.player.vehicle, Some(boat), "he sits in it still");
      for id in [near, stays, leaves, kept, boat] {
        let at = session.entities.get(id).expect("it is there").body.pos;
        assert!(at.y > floor - 0.1, "it fell to {at:?}");
      }
    }
    session.close().expect("closes");
  }

  #[test]
  fn r605_a_world_opens_with_the_land_that_he_is_seen_in() {
    // Aboard, where his own place is four million blocks from it.
    let dir = scratch("r605_opens");
    let (mut session, ship) = at_the_pier(&dir);
    let deck = block_feet(ship.dock_cell([36, 21, 4]));
    stand(&mut session, deck);
    run(&mut session, 1);
    session.close().expect("closes");
    let mut again = reopen(&dir);
    // The docks round him are kept before any ship is known.
    let own = again.player_chunk();
    assert_eq!(again.kept_rects(), vec![ChunkRect::around(own, DOCK_RING)]);
    run(&mut again, 1);
    let view = again.work.view.clone().expect("the land was surveyed");
    assert_eq!(view.0, ship.land_cell([36, 21, 4]).chunk());
    assert!((again.player.body.pos - deck).length() < 1e-6);
    assert_eq!(again.aboard(), Some(ship.id()));
    // Then they are those of his ship, and a walk aboard changes nothing.
    let docks = ship.chunks().grown(DOCK_RING);
    assert!(again.kept_rects().contains(&docks));
    let before = again.kept_rects();
    let stern = block_feet(ship.dock_cell([2, 21, 16]));
    stand(&mut again, stern);
    assert_eq!(again.kept_rects(), before);
    // In the land nothing of it holds.
    assert!(again.level.end.site(ship.id()) == Some(true));
    again.close().expect("closes");
  }
}
