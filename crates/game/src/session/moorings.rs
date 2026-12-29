//! The End ships at their piers: the look through a site before a ship may
//! lie there, the wards and the zones without hostile creatures, the pier
//! and the first stones of the road, and the look of the ships in range
//! (docs/end_ship_design.md, 4.4, 7.5 and 9; R605).
//!
//! OLD WORLDS. A site where a player has built gets no ship, no pier and no
//! ward, for ever, and the level remembers it. Pier and stones are written
//! into chunks that were saved before they existed, over air and End Stone
//! alone, so nothing of the player's is replaced.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, RockKind};
use haiku_core::{Aabb, BlockPos, ChunkPos, PosMap, Vec3, CHUNK_WIDTH};
use haiku_gen::{pier_cells, CellBox, GreatShip, Harbour, RoadStone};
use haiku_mobs::NoSpawnZones;
use haiku_save::VoyageStage;
use haiku_world::SetBlockFlags;

use super::{block_feet, Session};
use crate::near_ship::NearShip;
use crate::ship_look::ShipLook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks between two removals of the hostile creatures of the zones, and
/// between two looks at the first stones (APPROX, R605): one second.
const PERIOD: u64 = 20;

/// How far the island of a mooring reaches from its middle, in blocks: the
/// largest radius of an island and the wobble of its edge, with a block to
/// spare (APPROX, R605).
const ISLAND_REACH: i32 = 26;

/// How far the harbour reaches from its middle, in blocks: half its island,
/// the moles, and the boats at the low quay (APPROX, R605, R642): 116.
const HARBOUR_REACH: i32 = Harbour::HALF + 52;

/// How near the harbour must be for its zone to count, in chunks: natural
/// spawning reaches 8 chunks from the player, and the harbour 7 from its
/// middle (APPROX, R605).
const HARBOUR_NEAR: i32 = 16;

/// The highest layer of the zones without hostile creatures round a mooring
/// and round the harbour (APPROX, R640). Over it lies the stage of the
/// dragon, on which a creature that somebody brings may stay
/// (docs/dragon_design.md, 4.2 and 4.3).
const QUIET_TOP: i32 = 143;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Looks through one chunk of the land of one site that has no answer yet,
  /// and gives the answer when it is known (section 4.4 of the design;
  /// R605). A chunk waits until it is `Full`.
  ///
  /// One chunk with something of a player's in it refuses the site. It is
  /// open when all of its chunks were free.
  pub(super) fn look_through_a_site(&mut self) {
    let mut ships = self.fleet.near.iter().enumerate();
    let next = ships.find_map(|(which, near)| {
      let mut unseen = near.unseen.iter();
      let place = unseen.position(|pos| self.is_full(*pos))?;
      Some((which, place))
    });
    let Some((which, place)) = next else {
      return;
    };
    let chunk = self.fleet.near[which].unseen.swap_remove(place);
    let free = self.is_free(&self.fleet.near[which], chunk);
    if !free || self.fleet.near[which].unseen.is_empty() {
      self.answer_site(which, free);
    }
  }

  /// Whether the part of the site of `near` in the `Full` chunk `chunk`
  /// holds nothing of a player's: no block entity, and no block but air, and
  /// End Stone in the box of the pier, which begins on the island.
  ///
  /// No island reaches the box of the hull: her own ends 25 blocks from the
  /// mooring at the most and the box begins at 39, and every other one keeps
  /// away by rule 3 of the sites (section 7.4 of the design). So End Stone
  /// in it is the bridge or the tower of a player, who builds with what lies
  /// there (APPROX, R605).
  ///
  /// The blocks of the pier in their own cells count as free. The chunks of
  /// a save are written before its level, so after a crash between the two
  /// the pier may stand while the level knows of no answer (APPROX, R605).
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  fn is_free(&self, near: &NearShip, chunk: ChunkPos) -> bool {
    let c = self.world.content();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    let land = self.world.chunk(chunk).expect("a full chunk is loaded");
    let heights = self.world.dimension.heights;
    let (x, z) = (chunk.min_block_x(), chunk.min_block_z());
    let column = CellBox::new(
      [x, heights.min_y, z],
      [x + CHUNK_WIDTH - 1, heights.max_y(), z + CHUNK_WIDTH - 1],
    );
    let boxes = near.site_boxes();
    let [hull, _] = &boxes;
    let parts: Vec<CellBox> =
      boxes.iter().filter_map(|part| part.clip(&column)).collect();
    let held = self.block_entities.in_chunk(chunk);
    let inside = |at: BlockPos| parts.iter().any(|part| part.contains(at));
    if held.iter().any(|(at, _)| inside(*at)) {
      return false;
    }
    let ship = &near.ship;
    let pier: PosMap<BlockPos, BlockStateId> =
      pier_cells(ship.heading(), ship.mooring(), c)
        .into_iter()
        .filter(|(at, _)| at.chunk() == chunk)
        .collect();
    parts.iter().flat_map(|part| part.cells()).all(|at| {
      let state = land.block((at.x - x) as u8, at.y, (at.z - z) as u8);
      state == BlockStateId::AIR
        || (state == stone && !hull.contains(at))
        || pier.get(&at) == Some(&state)
    })
  }

  /// Writes the answer for the site of the ship `which` of `Fleet::near`
  /// into the level, for ever: a ship lies there when it is `open`.
  ///
  /// # Panics
  ///
  /// When the level has an answer already.
  fn answer_site(&mut self, which: usize, open: bool) {
    let near = &mut self.fleet.near[which];
    near.unseen.clear();
    near.open = open;
    let id = near.id();
    let end = &mut self.level.end;
    assert!(end.site(id).is_none(), "the site {id:?} has its answer");
    end.sites.push((id, open));
  }

  /// The ids of the sites where a player has built, which have no ship.
  pub(super) fn refused_sites(&self) -> Vec<ChunkPos> {
    let sites = self.level.end.sites.iter();
    sites.filter(|(_, open)| !open).map(|(id, _)| *id).collect()
  }

  /// Hands the wards to the world and the zones without hostile creatures to
  /// the entity store when they are not those of the last tick, and removes
  /// the hostile creatures that stand in a zone (the owner's point 4: no
  /// enemies; R605).
  ///
  /// On the stage of the dragon none may appear by itself either, but what
  /// a player brings there stays (docs/dragon_design.md, 4.5; R640). So the
  /// store is given that box too, and nothing is removed from it.
  pub(super) fn guard_ships(&mut self) {
    let wards = self.ward_boxes();
    if wards != self.fleet.wards {
      self.world.set_wards(wards.clone());
      self.fleet.wards = wards;
    }
    let quiet = self.quiet_zones();
    let mut closed = quiet.clone();
    closed.extend(self.story_no_spawn());
    let no_spawn = NoSpawnZones::from_boxes(closed);
    if no_spawn != self.fleet.no_spawn {
      self.close_zones(no_spawn.clone());
      self.fleet.no_spawn = no_spawn;
    }
    self.fleet.zones = NoSpawnZones::from_boxes(quiet);
    let due = self.world.game_time.is_multiple_of(PERIOD);
    if due && !self.fleet.zones.is_empty() {
      self.entities.remove_hostiles_in(&self.fleet.zones);
    }
  }

  /// The zones in which no hostile creature may be, as low and high corner:
  /// of each open ship what is warded and the island of her mooring, from
  /// the bottom of the world up to `QUIET_TOP`, and the harbour when the
  /// player is near it.
  fn quiet_zones(&self) -> Vec<([i32; 3], [i32; 3])> {
    let low = self.world.dimension.heights.min_y;
    let round = |middle: BlockPos, reach: i32| {
      let (x, z) = (middle.x, middle.z);
      let from = [x - reach, low, z - reach];
      (from, [x + reach, QUIET_TOP, z + reach])
    };
    let mut boxes = Vec::new();
    for near in self.fleet.near.iter().filter(|near| near.open) {
      boxes.push(round(near.ship.mooring(), ISLAND_REACH));
      let guarded = near.guarded(&self.level.end);
      boxes.extend(guarded.iter().map(|part| (part.lo, part.hi)));
    }
    let harbour = self.generator.harbour().centre();
    if harbour.chunk().chebyshev(self.land_chunk()) <= HARBOUR_NEAR {
      boxes.push(round(harbour, HARBOUR_REACH));
    }
    boxes
  }

  /// Writes the pier of each open ship into the loaded chunks that lack
  /// their part of it: those without the first floor cell of the pier in
  /// them (section 4.4 of the design; R605). The pier is warded, so nobody
  /// takes that cell away.
  ///
  /// It is looked at in every tick and before the player moves, so a chunk
  /// has its part before a walker can step into it.
  pub(super) fn keep_piers(&mut self) {
    for which in 0..self.fleet.near.len() {
      let near = &self.fleet.near[which];
      if !near.open {
        continue;
      }
      let ship = near.ship;
      let lacks = |(at, state): &&(BlockPos, BlockStateId)| {
        self.world.block(*at).is_some_and(|now| now != *state)
      };
      let keys = near.keystones.iter().filter(lacks);
      let bare: Vec<ChunkPos> = keys.map(|(at, _)| at.chunk()).collect();
      if !bare.is_empty() {
        self.write_pier(&ship, &bare);
      }
    }
  }

  /// Writes the cells of the pier of `ship` that lie in the loaded chunks
  /// `chunks`, over air and End Stone alone. A chunk that is not `Full` gets
  /// them without light and neighbour work, since its first light is still
  /// to be made.
  ///
  /// # Panics
  ///
  /// When one of the chunks is not loaded.
  fn write_pier(&mut self, ship: &GreatShip, chunks: &[ChunkPos]) {
    let c = self.world.content();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    for (at, state) in pier_cells(ship.heading(), ship.mooring(), c) {
      if !chunks.contains(&at.chunk()) {
        continue;
      }
      let now = self.world.block(at);
      let bare = now == Some(BlockStateId::AIR) || now == Some(stone);
      if !bare || now == Some(state) {
        continue;
      }
      let flags = if self.is_full(at.chunk()) {
        SetBlockFlags::DEFAULT
      } else {
        SetBlockFlags::RAW
      };
      self
        .world
        .set_block(at, state, flags)
        .unwrap_or_else(|e| panic!("a cell of the pier {at:?}: {e:?}"));
    }
  }

  /// Lays the first stones of the road of each open ship that lies at her
  /// pier, once a second: they are what one sees from her bridge (section
  /// 7.5 of the design; R605).
  pub(super) fn keep_first_stones(&mut self) {
    if !self.world.game_time.is_multiple_of(PERIOD) {
      return;
    }
    let c = self.world.content();
    let mut lay: Vec<Vec<(BlockPos, BlockStateId)>> = Vec::new();
    for near in self.fleet.near.iter().filter(|near| near.open) {
      let voyage = near.voyage(&self.level.end);
      if voyage.is_some_and(|v| v.stage != VoyageStage::Waking) {
        continue;
      }
      let is_bare = |stone: &&RoadStone| {
        let lamp = self.world.block(stone.lamp);
        near.is_first(stone) && lamp == Some(BlockStateId::AIR)
      };
      let bare = near.route.stones().iter().filter(is_bare);
      lay.extend(bare.map(|stone| stone.cells(c)));
    }
    for cells in lay {
      self.lay_stone(&cells);
    }
  }

  /// Lays the stone with these cells when every one of them is air in a
  /// `Full` chunk and nobody is in the box round them. Returns whether it
  /// did.
  ///
  /// None is laid in the site of a ship in range: it would lie in her hull,
  /// or pass for the work of a player when her site is looked through.
  ///
  /// # Panics
  ///
  /// When there is no cell.
  pub(super) fn lay_stone(
    &mut self,
    cells: &[(BlockPos, BlockStateId)],
  ) -> bool {
    let near = self.fleet.near.iter();
    let sites: Vec<CellBox> = near.flat_map(NearShip::site_boxes).collect();
    let is_bare = |at: BlockPos| {
      self.is_full(at.chunk())
        && self.world.block(at) == Some(BlockStateId::AIR)
        && !sites.iter().any(|site| site.contains(at))
    };
    if !cells.iter().all(|(at, _)| is_bare(*at)) {
      return false;
    }
    // One walk over the entities for the whole stone, and none for a stone
    // that has no place.
    let room = box_round(cells);
    let stands_there = self.player.body.aabb().intersects(&room);
    if stands_there || self.entities.occupied(room) {
      return false;
    }
    for &(at, state) in cells {
      self
        .world
        .set_block(at, state, SetBlockFlags::DEFAULT)
        .unwrap_or_else(|e| panic!("a cell of a stone {at:?}: {e:?}"));
    }
    true
  }

  /// Keeps the look of each ship in range: that of the voyage for the ship
  /// that is away, and for the others that of one asleep.
  pub(super) fn keep_looks(&mut self) {
    for which in 0..self.fleet.near.len() {
      let near = &self.fleet.near[which];
      if !near.shown {
        continue;
      }
      let (ship, look) = (near.ship, self.look_of(near));
      self.keep_look(&ship, look);
    }
  }

  /// The look of `near`: that of the voyage when she is the ship that is
  /// away, and else that of one asleep.
  pub(super) fn look_of(&self, near: &NearShip) -> ShipLook {
    let Some(voyage) = near.voyage(&self.level.end) else {
      return ShipLook::Asleep;
    };
    match voyage.stage {
      VoyageStage::Waking => ShipLook::Waking(voyage.ticks()),
      VoyageStage::Sailing => ShipLook::Awake,
      VoyageStage::Docked => ShipLook::Docked,
    }
  }
}

/// The smallest box round the cells `cells`.
///
/// # Panics
///
/// When there is none.
fn box_round(cells: &[(BlockPos, BlockStateId)]) -> Aabb {
  let cubes = cells
    .iter()
    .map(|(at, _)| Aabb::of_body(block_feet(*at), 1.0, 1.0));
  let both = |a: Aabb, b: Aabb| {
    let (lo, hi) = (a.min, a.max);
    Aabb::new(
      Vec3::new(lo.x.min(b.min.x), lo.y.min(b.min.y), lo.z.min(b.min.z)),
      Vec3::new(hi.x.max(b.max.x), hi.y.max(b.max.y), hi.z.max(b.max.z)),
    )
  };
  cubes.reduce(both).expect("a stone has cells")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::{Content, ItemKind, MobKind};
  use haiku_core::{ChunkRect, DimensionId, DragonAct, EndGate};
  use haiku_items::{BlockEntity, Container, ItemStack};
  use haiku_mobs::SpawnReason;

  use super::super::stronghold_fixture::{
    docks_full, open, reopen, run, run_until, scratch, stand, wait_ring,
  };
  use super::*;
  use crate::arrival::Landing;

  /// A session in the End without creatures, and the ship nearest to the
  /// origin. The player stands at her mooring, and no tick has run.
  fn in_the_end(dir: &Path) -> (Session, GreatShip) {
    let mut session = open(dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    session.world.rules.spawn_mobs = false;
    let ship = session
      .generator
      .great_ship_nearest(0, 0, &[])
      .expect("a ship within reach");
    stand(&mut session, block_feet(ship.mooring()));
    (session, ship)
  }

  /// Runs `session` with the player at `feet` until the level has the answer
  /// for the site of `ship`, and returns it.
  fn wait_answer(
    session: &mut Session,
    ship: &GreatShip,
    feet: Vec3,
  ) -> bool {
    run_until(session, "the answer of the site", Some(feet), |s| {
      s.level.end.site(ship.id()).is_some()
    });
    session.level.end.site(ship.id()).expect("it was waited for")
  }

  /// The ship of `ship`'s site in `session`, which has to be in range.
  fn near<'a>(session: &'a Session, ship: &GreatShip) -> &'a NearShip {
    let mut ships = session.fleet.near.iter();
    ships.find(|n| n.id() == ship.id()).expect("she is in range")
  }

  /// The state of the block of `kind`.
  fn state(kind: BlockKind) -> BlockStateId {
    Content::get().blocks.default_state(kind)
  }

  /// Sets the loaded cell `at`, as a command does.
  fn set(session: &mut Session, at: BlockPos, to: BlockStateId) {
    session
      .world
      .set_block(at, to, SetBlockFlags::DEFAULT)
      .expect("the cell is loaded");
  }

  #[test]
  fn r605_a_chest_under_the_hull_refuses_the_site_for_ever() {
    let c = Content::get();
    let dir = scratch("r605_refused");
    let (mut session, ship) = in_the_end(&dir);
    // The chest stands in the air where her hold would be, in a chunk that
    // was saved before the ship was thought of.
    let at = ship.land_cell([60, 10, 16]);
    let bare = session.generator.generate_terrain(at.chunk());
    session.world.insert_terrain(bare);
    set(&mut session, at, state(BlockKind::Chest));
    let mut slots = Container::new(27);
    *slots.slot_mut(4) = Some(ItemStack::of(ItemKind::Stick, 5, c));
    let chest = BlockEntity::Chest(slots);
    session.block_entities.insert(at, chest.clone());
    let feet = block_feet(ship.mooring());
    assert!(!wait_answer(&mut session, &ship, feet));
    run(&mut session, 25);
    // No ship, no pier, no ward, and she is not named.
    let check = |session: &Session| {
      assert_eq!(session.level.end.site(ship.id()), Some(false));
      assert!(session.fleet.near.iter().all(|n| n.id() != ship.id()));
      let sights = session.ship_sights();
      assert!(sights.iter().all(|sight| sight.id != ship.id()));
      let natural =
        [state(BlockKind::Rock(RockKind::EndStone)), BlockStateId::AIR];
      for (cell, _) in pier_cells(ship.heading(), ship.mooring(), c) {
        assert!(!session.world.is_warded(cell), "{cell:?}");
        if let Some(now) = session.world.block(cell) {
          assert!(natural.contains(&now), "{cell:?}");
        }
      }
      assert!(!session.world.is_warded(at));
      let m = ship.mooring();
      let city = session.locate_end_city().expect("another one").lines;
      let place = format!("moored at {} {} {},", m.x, m.y, m.z);
      assert!(!city[0].contains(&place), "{city:?}");
    };
    check(&session);
    // The chest is his as before.
    assert_eq!(session.block_entities.get(at), Some(&chest));
    // It stays so in a world that opens again, also when the chest goes.
    session.close().expect("closes");
    let mut again = reopen(&dir);
    stand(&mut again, feet);
    run(&mut again, 3);
    check(&again);
    again.block_entities.remove(at);
    if again.world.block(at).is_some() {
      set(&mut again, at, BlockStateId::AIR);
    }
    run(&mut again, 25);
    check(&again);
    again.close().expect("closes");
  }

  #[test]
  fn r605_a_block_within_5_of_the_hull_or_1_of_the_pier_is_no_free_land() {
    let dir = scratch("r605_free");
    let (mut session, ship) = in_the_end(&dir);
    let at = session.player.body.pos;
    let end = &session.level.end;
    session.fleet.gather(&session.generator, end, at, 4);
    // The chunks of the mast top and of the last row of the pier, natural.
    let [hull, pier] = near(&session, &ship).site_boxes();
    let top = ship.land_cell([80, 74, 16]);
    let rail = ship.land_cell([39, 21, -20]);
    for chunk in [top.chunk(), rail.chunk()] {
      if session.world.chunk(chunk).is_none() {
        let bare = session.generator.generate_terrain(chunk);
        session.world.insert_terrain(bare);
      }
    }
    let free = |session: &Session, cell: BlockPos| {
      session.is_free(near(session, &ship), cell.chunk())
    };
    let planks = state(BlockKind::Rock(RockKind::Cobblestone));
    let roof = BlockPos::new(top.x, hull.hi[1], top.z);
    let over = BlockPos::new(rail.x, pier.hi[1], rail.z);
    for cell in [roof, over] {
      assert!(free(&session, cell), "nobody was here");
      set(&mut session, cell.add(0, 1, 0), planks);
      assert!(free(&session, cell), "it is far enough above");
      set(&mut session, cell.add(0, 1, 0), BlockStateId::AIR);
      set(&mut session, cell, planks);
      assert!(!free(&session, cell), "{cell:?}");
      set(&mut session, cell, BlockStateId::AIR);
    }
    // The pier begins on an island of End Stone. In the place of the hull it
    // is the bridge of a player.
    let stone = state(BlockKind::Rock(RockKind::EndStone));
    for (cell, natural) in [(over, true), (roof, false)] {
      set(&mut session, cell, stone);
      assert_eq!(free(&session, cell), natural, "{cell:?}");
      set(&mut session, cell, BlockStateId::AIR);
    }
    // The pier itself, which a crash may have left without the answer, is
    // no work of his. Any other block in its cells is.
    session.write_pier(&ship, &[rail.chunk()]);
    let floor = rail.add(0, -1, 0);
    let there = session.world.block(floor);
    assert_ne!(there, Some(BlockStateId::AIR), "the pier is there");
    assert!(free(&session, rail));
    set(&mut session, floor, planks);
    assert!(!free(&session, rail));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r605_a_free_site_gets_its_pier_its_wards_and_no_enemies() {
    let c = Content::get();
    let dir = scratch("r605_open");
    let (mut session, ship) = in_the_end(&dir);
    let feet = block_feet(ship.mooring());
    // Until it is looked through she is drawn, and nothing else.
    run_until(&mut session, "the first look", Some(feet), |s| {
      !s.fleet.near.is_empty()
    });
    assert!(near(&session, &ship).shown && !near(&session, &ship).open);
    let deck = ship.dock_cell([80, 30, 16]);
    assert!(!session.world.is_warded(deck), "no ward yet");
    assert!(wait_answer(&mut session, &ship, feet));
    assert!(near(&session, &ship).open && docks_or_wait(&mut session, feet));
    // The whole pier, since all of it was loaded for the look.
    let pier = pier_cells(ship.heading(), ship.mooring(), c);
    for &(at, want) in &pier {
      assert_eq!(session.world.block(at), Some(want), "at {at:?}");
    }
    // The ship and her place, 5 blocks round them, and the pier.
    let warded = |s: &Session, at: BlockPos| s.world.is_warded(at);
    for plan in [[80, 30, 16], [0, 0, 0], [159, 74, 32], [36, 21, -5]] {
      assert!(warded(&session, ship.dock_cell(plan)), "{plan:?}");
      assert!(warded(&session, ship.land_cell(plan)), "{plan:?}");
    }
    assert!(warded(&session, ship.dock_cell([0, 0, 0]).add(0, -5, 0)));
    assert!(!warded(&session, ship.dock_cell([0, 0, 0]).add(0, -6, 0)));
    assert!(warded(&session, ship.mooring()), "the pier");
    assert!(!warded(&session, ship.mooring().add(0, -2, 0)), "the island");
    // A hostile creature that a command puts there is gone in a second, and
    // one of the island cannot appear.
    let zones = session.entities.no_spawn_zones();
    assert!(zones.refuses(ship.mooring().add(9, 0, 9)), "the island");
    assert!(zones.refuses(ship.dock_cell([80, 21, 16])), "her deck");
    for (mob, stays) in [(MobKind::Zombie, false), (MobKind::Pig, true)] {
      let id = session
        .entities
        .summon(
          mob,
          block_feet(ship.land_cell([36, 21, -30])),
          SpawnReason::Command,
          &session.world,
          &mut session.rng,
        )
        .expect("the pier is free");
      run(&mut session, 21);
      assert_eq!(session.entities.get(id).is_some(), stays, "{mob:?}");
      session.entities.remove(id);
    }
    session.close().expect("closes");
  }

  /// Runs `session` with the player at `feet` until the docks in range are
  /// `Full`. Returns true, for an assertion that names it.
  fn docks_or_wait(session: &mut Session, feet: Vec3) -> bool {
    run_until(session, "the docks", Some(feet), docks_full);
    docks_full(session)
  }

  #[test]
  fn r640_the_zones_end_under_the_stage_of_the_dragon() {
    let dir = scratch("r640_zone_top");
    let (mut session, ship) = in_the_end(&dir);
    session.level.end.sites.push((ship.id(), true));
    // R644: while the stage stands it has a box of its own over the harbour.
    session.level.dragon.act = DragonAct::Gone;
    session.story.act = DragonAct::Gone;
    run(&mut session, 1);
    let refuses = |session: &Session, at: BlockPos, y: i32| {
      let zones = session.entities.no_spawn_zones();
      zones.refuses(BlockPos::new(at.x, y, at.z))
    };
    let island = ship.mooring().add(9, 0, 9);
    let harbour = session.generator.harbour().centre().add(20, 0, 20);
    for (what, at) in [("the island", island), ("the harbour", harbour)] {
      let feet = block_feet(at.add(0, 2, 0));
      stand(&mut session, feet);
      run(&mut session, 1);
      for (y, closed) in [(0, true), (72, true), (143, true), (144, false)] {
        assert_eq!(refuses(&session, at, y), closed, "{what} at {y}");
      }
      assert!(!refuses(&session, at, 319), "{what}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r640_a_trip_inside_the_end_keeps_the_zones_without_monsters() {
    let dir = scratch("r640_zones");
    let (mut session, ship) = in_the_end(&dir);
    session.level.end.sites.push((ship.id(), true));
    let feet = block_feet(ship.mooring());
    run(&mut session, 1);
    let zones = session.entities.no_spawn_zones().clone();
    assert!(zones.refuses(ship.mooring()), "her pier is quiet");
    let travels = session.travels();
    for (gate, landing) in [
      (EndGate::Old, Landing::EndPlatform),
      (EndGate::Harbour, Landing::Quay),
    ] {
      session.take_gate(gate).expect("the disk takes it");
      assert_eq!(session.dimension(), DimensionId::End);
      let trip = session.arrival.take().expect("its land is waited for");
      assert_eq!(trip.landing, landing, "{gate:?}");
      let focus = block_feet(trip.focus());
      assert_eq!(session.player.body.pos, focus, "{gate:?}");
      // He is back at once, and the strongholds have handed over that there
      // is no zone, as after every trip.
      stand(&mut session, feet);
      run(&mut session, 1);
      assert_eq!(session.entities.no_spawn_zones(), &zones, "{gate:?}");
    }
    assert_eq!(session.travels(), travels + 2, "the renderer begins anew");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r605_a_pier_is_written_once_and_over_nothing_of_a_players() {
    let c = Content::get();
    let dir = scratch("r605_pier");
    let (mut session, ship) = in_the_end(&dir);
    let feet = block_feet(ship.mooring());
    assert!(wait_answer(&mut session, &ship, feet));
    let cells = pier_cells(ship.heading(), ship.mooring(), c);
    // The floor of the chunk that holds the most of the pier. Its first
    // cell is the keystone.
    let floor_of = |key: BlockPos| -> Vec<BlockPos> {
      let places = cells.iter().map(|(at, _)| *at);
      places
        .filter(|at| at.y == key.y && at.chunk() == key.chunk())
        .collect()
    };
    let keys = near(&session, &ship).keystones.iter();
    let floor = keys
      .map(|(at, _)| floor_of(*at))
      .max_by_key(Vec::len)
      .expect("a pier has keystones");
    let (key, gone, gold) = (floor[0], floor[1], floor[2]);
    let other = state(BlockKind::Rock(RockKind::Cobblestone));
    set(&mut session, gone, BlockStateId::AIR);
    set(&mut session, gold, other);
    stand(&mut session, feet);
    run(&mut session, 5);
    // A command may change it, and it stays as the command left it.
    assert_eq!(session.world.block(gone), Some(BlockStateId::AIR));
    assert_eq!(session.world.block(gold), Some(other));
    // A chunk without its keystone has not got its part of the pier.
    set(&mut session, key, BlockStateId::AIR);
    run(&mut session, 1);
    for (at, want) in &cells {
      let now = session.world.block(*at);
      if *at == gold {
        assert_eq!(now, Some(other), "it is no air and no End Stone");
      } else {
        assert_eq!(now, Some(*want), "at {at:?}");
      }
    }
    session.close().expect("closes");
  }

  #[test]
  fn r605_the_first_stones_are_laid_and_not_laid_twice() {
    let c = Content::get();
    let dir = scratch("r605_stones");
    let (mut session, ship) = in_the_end(&dir);
    let route = session.generator.ship_route(&ship);
    let stone = &route.stones()[0];
    let cells = stone.cells(c);
    // In the air over the stone, from where her hull is in range.
    let feet = block_feet(stone.lamp.add(0, 4, 0));
    stand(&mut session, feet);
    assert!(wait_answer(&mut session, &ship, feet));
    assert!(near(&session, &ship).is_first(stone));
    let rod = cells.iter().find(|(at, _)| *at == stone.lamp);
    let rod = rod.expect("the lamp is one of its cells").1;
    run_until(&mut session, "the stone", Some(feet), |s| {
      s.world.block(stone.lamp) == Some(rod)
    });
    for &(at, want) in &cells {
      assert_eq!(session.world.block(at), Some(want), "at {at:?}");
    }
    // He takes the lamp and leaves the rest: nothing is put back.
    set(&mut session, stone.lamp, BlockStateId::AIR);
    for _ in 0..25 {
      stand(&mut session, feet);
      run(&mut session, 1);
    }
    assert_eq!(session.world.block(stone.lamp), Some(BlockStateId::AIR));
    // Nor is it laid round somebody who stands in its place.
    for &(at, _) in &cells {
      set(&mut session, at, BlockStateId::AIR);
    }
    stand(&mut session, block_feet(cells[0].0));
    assert!(!session.lay_stone(&cells));
    stand(&mut session, feet);
    assert!(session.lay_stone(&cells));
    // Nor in the place of a ship, seen from above her.
    wait_ring(&mut session, block_feet(ship.land_cell([100, 80, 16])));
    let hold = ship.land_cell([100, 40, 16]);
    let inside = [(hold, rod)];
    assert_eq!(session.world.block(hold), Some(BlockStateId::AIR));
    assert!(!session.lay_stone(&inside));
    session.close().expect("closes");
  }

  #[test]
  fn r605_the_land_of_a_site_is_loaded_beyond_the_load_radius() {
    let dir = scratch("r605_site_land");
    let (mut session, ship) = in_the_end(&dir);
    let feet = block_feet(ship.mooring());
    run(&mut session, 1);
    let site = near(&session, &ship).site_chunks();
    let reach = session.load_radius();
    let far = site
      .positions()
      .find(|pos| pos.chebyshev(session.land_chunk()) > reach + 1)
      .expect("she is longer than the load radius");
    let keeps = |s: &Session| {
      s.kept_rects().iter().any(|rect: &ChunkRect| rect.contains(far))
    };
    assert!(keeps(&session));
    assert!(wait_answer(&mut session, &ship, feet));
    assert!(!keeps(&session), "nobody needs it any more");
    run_until(&mut session, "the end of it", Some(feet), |s| {
      s.world.chunk(far).is_none()
    });
    session.close().expect("closes");
  }
}
