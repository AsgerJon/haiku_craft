//! Travel through portals: between the Overworld and the Nether through
//! Nether Portals (Spec 1.3.4, 1.3.5, R249), and between the Overworld and
//! the End through End Portals (Spec 1.3.6, R392).
//!
//! Only the player's dimension is loaded and simulated. A trip saves and
//! unloads every chunk of the old dimension, then builds the new one's
//! world, generator, workers, and entity stores; the shared clock,
//! weather, rules, and spawn carry over (APPROX, R249). What it waits for
//! before that, and what works beside the game for it, is in `leaving.rs`
//! (R720).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;
use std::time::Instant;

use haiku_content::BlockKind;
use haiku_core::{
  mix64, Axis, BlockPos, ChunkPos, DimensionId, EndGate, Rng, Vec3,
  HORIZONTAL_LIMIT,
};
use haiku_gen::{FortressMap, Generator};
use haiku_items::BlockEntities;
use haiku_mobs::{EntityStore, NaturalSpawner};
use haiku_player::GameMode;
use haiku_save::ChunkCapture;
use haiku_world::{PortalFrame, World};

use super::far_ship::FarShip;
use super::{Session, WORLD_RNG_SALT};
use crate::arrival::{Arrival, Landing};
use crate::chunk_loader::ChunkLoader;
use crate::fleet::Fleet;
use crate::game_error::GameError;
use crate::land_work::LandWork;
use crate::perf_phase::Phase;
use crate::portal_timer::{CREATIVE_DELAY, SURVIVAL_DELAY};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The search radius for a portal in the Nether, in blocks (Spec 1.3.5
/// (L157)).
const NETHER_SEARCH_RADIUS: i32 = 16;

/// The search radius for a portal in the Overworld, in blocks (Spec
/// 1.3.5 (L157)).
const OVERWORLD_SEARCH_RADIUS: i32 = 128;

/// Chunks around a known portal that are `Full` before it is checked.
const CANDIDATE_RING: i32 = 1;

/// Chunks around the target that are `Full` before a new portal's site
/// is searched: the 16 block search and the frame fit in two chunks.
const SITE_RING: i32 = 2;

/// How far inside the world limit a scaled target is kept, in blocks
/// (Spec 1.3.5 (L156); the margin is APPROX, R249).
const BORDER_MARGIN: i32 = 16;

/// The x of the fixed arrival point in the End (Spec 1.3.6 (L164), R392).
const END_ARRIVAL_X: i32 = 100;

/// The y of the fixed arrival point in the End: the feet stand on the
/// platform at 50 (Spec 1.3.6 (L164), R392).
const END_ARRIVAL_Y: i32 = 50;

/// The z of the fixed arrival point in the End (Spec 1.3.6 (L164), R392).
const END_ARRIVAL_Z: i32 = 0;

/// Ticks an End Portal trip waits before it starts: none, so the trip
/// starts as the player steps in (APPROX, R392: Spec 1.3.6 gives no delay
/// for the End Portal, only the cooldown of 1.3.4).
const END_PORTAL_DELAY: u32 = 0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// The dimension the player is in (R249).
  pub fn dimension(&self) -> DimensionId {
    self.dimension
  }

  /// How many times the player has changed dimension this session. The
  /// renderer drops its meshes when this changes (R249).
  pub fn travels(&self) -> u64 {
    self.travels
  }

  /// Whether a portal trip waits for its destination (R249).
  pub fn arriving(&self) -> bool {
    self.arrival.is_some()
  }

  /// The share of the portal delay the player has gathered, from 0 to 1.
  /// The renderer shows the portal overlay and its warp from this (R254).
  /// It is 1 as long as his trip through any portal waits, so that he sees
  /// that he is on his way (R720).
  pub fn portal_progress(&self) -> f32 {
    if self.waits_in_portal() && self.portal_at().is_some() {
      return 1.0;
    }
    self.portal_timer.progress(self.portal_delay())
  }

  /// The travel delay of the player: none in creative, else 80 ticks
  /// (Spec 1.3.4).
  fn portal_delay(&self) -> u32 {
    if self.player.game_mode == GameMode::Creative {
      CREATIVE_DELAY
    } else {
      SURVIVAL_DELAY
    }
  }

  /// Step 14b: the player's portal time; travels when it is used up
  /// (Spec 1.3.4).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when saving the old dimension fails.
  pub(super) fn tick_portal(&mut self) -> Result<(), GameError> {
    // R640: nobody leaves the end of the dragon by a step. The time in the
    // portal does not run either.
    if self.gates_shut() {
      return Ok(());
    }
    if self.is_away() || self.player.dead {
      return Ok(());
    }
    let Some((cell, kind)) = self.portal_at() else {
      let delay = self.portal_delay();
      self.portal_timer.tick(false, delay);
      return Ok(());
    };
    if portal_destination(self.dimension, kind).is_none() {
      return Ok(());
    }
    let delay = match kind {
      BlockKind::EndPortal => END_PORTAL_DELAY,
      _ => self.portal_delay(),
    };
    if self.portal_timer.tick(true, delay) {
      self.travel(cell, kind)?;
    }
    Ok(())
  }

  /// Whether he stands in a portal that has shut since it took him: her end
  /// has begun while his trip waited (R640, R720).
  pub(super) fn is_in_shut_gate(&self) -> bool {
    self.gates_shut() && self.portal_at().is_some()
  }

  /// A portal cell the player's box overlaps, with its kind, if any: a
  /// Nether Portal or an End Portal (Spec 1.3.4, 1.3.6).
  fn portal_at(&self) -> Option<(BlockPos, BlockKind)> {
    let b = self.player.body.aabb();
    let content = self.world.content();
    let lo = BlockPos::containing(b.min);
    let hi = BlockPos::containing(b.max);
    for y in lo.y..=hi.y {
      for z in lo.z..=hi.z {
        for x in lo.x..=hi.x {
          let p = BlockPos::new(x, y, z);
          let kind = self.world.block(p).map(|s| content.blocks.kind_of(s));
          if let Some(k) = kind.filter(|k| {
            matches!(k, BlockKind::NetherPortal | BlockKind::EndPortal)
          }) {
            return Some((p, k));
          }
        }
      }
    }
    None
  }

  /// Takes the player through the portal at `cell`, of `kind`, to the
  /// other dimension (Spec 1.3.5, 1.3.6). The destination is chosen once
  /// its chunks load (`finish_arrival`).
  fn travel(
    &mut self,
    cell: BlockPos,
    kind: BlockKind,
  ) -> Result<(), GameError> {
    let from = self.dimension;
    let Some(to) = portal_destination(from, kind) else {
      return Ok(());
    };
    // R604: the exit portal and the bath of the house make the same trip.
    // R640: two gates of the stage and of the harbour lead to another place
    // of the End, and all others home.
    if from == DimensionId::End && kind == BlockKind::EndPortal {
      return match self.gate_at(cell) {
        Some(gate @ (EndGate::Old | EndGate::Harbour)) => {
          self.take_gate(gate)
        }
        Some(EndGate::Home) | None => self.leave_end(),
      };
    }
    // R539 (design 13.5): the way out of the End leads to the dimension
    // of the player's respawn point.
    let to = if from == DimensionId::End {
      self.exit_dimension()
    } else {
      to
    };
    let (landing, target, axis, candidates) = match kind {
      BlockKind::EndPortal => {
        // R640: where it leads goes by the story of the dragon.
        let (landing, target) = self.end_landing();
        (landing, target, Axis::X, Vec::new())
      }
      // R538: the two portals of a stronghold lead to each other and to
      // nothing else, and are not looked for or built (design 13.3).
      _ if self.portal_link(cell).is_some() => {
        let link = self.portal_link(cell).expect("the link was read");
        assert_eq!(link.to, to, "a paired portal leads to the other side");
        (Landing::Paired(link), link.arrival, Axis::X, Vec::new())
      }
      _ => {
        let axis =
          self.world.portal_frame_at(cell).map_or(Axis::X, |f| f.axis);
        let target = scaled_target(self.player.body.pos, from, to);
        let candidates = self.portal_candidates(to, target);
        (Landing::NetherPortal, target, axis, candidates)
      }
    };
    let arrival = Arrival {
      target,
      axis,
      candidates,
      landing,
    };
    self.leave_for(to, arrival)
  }

  /// Takes the player out of the End, as the exit portal and the bath of the
  /// house at the harbour do (R604): to his bed or his respawn anchor, in
  /// its dimension, or to the world spawn point when he has neither (design
  /// 13.5, R539). `land_at_exit` ends the trip.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when saving the End fails.
  pub(super) fn leave_end(&mut self) -> Result<(), GameError> {
    let to = self.exit_dimension();
    let arrival = Arrival {
      target: self.exit_target(),
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Spawn,
    };
    self.leave_for(to, arrival)
  }

  /// Changes to the dimension `to` and lets the player wait there for the
  /// land of `arrival`. Whoever calls it has asked whether that can be now
  /// (`may_leave_for`). The way into the dream begins here too (R616).
  ///
  /// # Errors
  ///
  /// As `switch_dimension`.
  pub(super) fn set_out(
    &mut self,
    to: DimensionId,
    arrival: Arrival,
  ) -> Result<(), GameError> {
    self.switch_dimension(to)?;
    // R564: the player is not ticked while the other side loads, so the
    // wind of a glide into the portal would play on at its last level.
    self.hush();
    self.arrival = Some(arrival);
    self.wait_at_focus();
    self.portal_timer.arrived();
    Ok(())
  }

  /// The known portals of `to` within its search radius of `target`,
  /// nearest first (Spec 1.3.5 (L157)).
  fn portal_candidates(
    &self,
    to: DimensionId,
    target: BlockPos,
  ) -> Vec<BlockPos> {
    let radius = match to {
      DimensionId::Nether => NETHER_SEARCH_RADIUS,
      DimensionId::Overworld => OVERWORLD_SEARCH_RADIUS,
      // The End is entered at a fixed point, never by a portal search
      // (Spec 1.3.6, R392).
      DimensionId::End | DimensionId::Aether => {
        panic!("{to:?} has no portal search (Spec 1.3.6, R390)")
      }
    };
    let mut found: Vec<BlockPos> = self
      .level
      .portals
      .iter()
      .filter(|(d, p)| {
        *d == to
          && (p.x - target.x).abs() <= radius
          && (p.z - target.z).abs() <= radius
      })
      .map(|&(_, p)| p)
      .collect();
    found.sort_by_key(|p| {
      let (dx, dy, dz) = (
        i64::from(p.x - target.x),
        i64::from(p.y - target.y),
        i64::from(p.z - target.z),
      );
      (dx * dx + dy * dy + dz * dz, p.x, p.y, p.z)
    });
    found
  }

  /// Saves and unloads the player's dimension and opens `to` in its
  /// place, empty of chunks (R249). An open menu closes first, its loose
  /// items dropped where the player stood.
  ///
  /// By whatever way he leaves the dream, it ends here, and here begins the
  /// mark that his place is one of the dream (docs/aether_design.md, 8.5;
  /// R618). The files hold him where he set out from.
  ///
  /// It is one tick, and the picture stands still in it. By reckoning that
  /// takes 10 ms for 1,764 chunks and 30 for 4,900 (R720). So whoever calls
  /// it asks `may_leave_for` first. The save thread writes what is left
  /// behind while the other side loads already (R653), the land of the dream
  /// and that before it too (R704), and a disk that refuses it is tried
  /// again as after every other save.
  ///
  /// # Errors
  ///
  /// As `finish_saving`, and as `open_story`.
  ///
  /// # Panics
  ///
  /// When a generated chest or dispenser of the old dimension is not
  /// filled yet: `keep_decorated` fills each one in the step that places
  /// it (R572).
  pub(super) fn switch_dimension(
    &mut self,
    to: DimensionId,
  ) -> Result<(), GameError> {
    let began = Instant::now();
    self.close_down()?;
    self.perf.record(Phase::TravelClose, began.elapsed());
    let mark = Instant::now();
    let as_saved = self.unload_land();
    self.perf.record(Phase::TravelLand, mark.elapsed());
    let mark = Instant::now();
    self.write_behind();
    self.perf.record(Phase::TravelWrite, mark.elapsed());
    let mark = Instant::now();
    self.open_side(to, as_saved)?;
    self.perf.record(Phase::TravelOpen, mark.elapsed());
    self.perf.record(Phase::Travel, began.elapsed());
    Ok(())
  }

  /// The first part of a change of dimension: ends all that he does here and
  /// all that belongs to this dimension, so that its land can be written as
  /// it stays.
  ///
  /// # Errors
  ///
  /// As `finish_saving`.
  fn close_down(&mut self) -> Result<(), GameError> {
    // R619: before anything is written, since the thread of the maps reads
    // the land that he goes to.
    self.forget_lands();
    // R618: before the first chunk leaves the world. A save that is under
    // way may be refused, and it marks its chunks as changed again only as
    // long as they are loaded. R720: a trip of the game has waited for it.
    if self.saving.is_some() {
      self.finish_saving()?;
    }
    self.stop_choosing();
    // R604, R618: the bed of the dream is not reached from another
    // dimension, and the save below would write nothing while he waits for
    // it. One who goes on to another place on his way home keeps that way.
    self.break_off_sleep();
    self.close_menu();
    // R424: a sign being edited belongs to the dimension it was in.
    self.player.sign_edit = None;
    // R601: so does a lectern, and the book in the hand closes with it.
    self.reading = None;
    // R605: before the save, so that the files too have every End ship at
    // her pier. By whatever way he leaves, none is away without him.
    self.leave_ships();
    // R640: the story of the dragon knows that he is gone, and what still
    // waits for its place falls at his feet and is saved with the land.
    self.leave_story();
    self.drop_waiting();
    // R584: the chunks that a worker decorates belong to this dimension,
    // and the workers go with it.
    self.recall_land();
    // R679: what grows is not saved, and the world of it goes.
    self.settle_sculk();
    // R572: every chunk of this dimension is saved and dropped here, and
    // the light queue goes with the world, so its work is finished first.
    self.world.process_light(usize::MAX);
    Ok(())
  }

  /// The last part of a change of dimension: opens `to` in the place of the
  /// dimension whose land is gone. `as_saved` is the part of that land which
  /// the files hold just as it is, for the thread that sweeps.
  ///
  /// # Errors
  ///
  /// As `open_story`.
  ///
  /// # Panics
  ///
  /// As `switch_dimension`.
  fn open_side(
    &mut self,
    to: DimensionId,
    as_saved: Vec<ChunkCapture>,
  ) -> Result<(), GameError> {
    let c = self.world.content();
    let seed = self.level.seed;
    let salt = WORLD_RNG_SALT ^ (u64::from(to.code()) << 8);
    let rng = Rng::new(mix64(seed as u64 ^ self.world.game_time ^ salt));
    let mut world = World::new_in(to.dimension_type(), seed, rng, c);
    world.game_time = self.world.game_time;
    world.clock = self.world.clock;
    world.weather = self.world.weather;
    world.rules = self.world.rules.clone();
    world.difficulty = self.world.difficulty;
    world.difficulty_locked = self.world.difficulty_locked;
    world.spawn = self.world.spawn;
    world.spawn_angle = self.world.spawn_angle;
    world.settle_weather();
    self.world = world;
    // R616: before any land of the dream is asked for, or its pool runs out
    // over the edge.
    self.guard_aether();
    let world_type = self.level.world_type;
    let generator = Arc::new(Generator::for_world(world_type, to, seed, c));
    let workers = ChunkLoader::new(Arc::clone(&generator), self.threads);
    let workers = std::mem::replace(&mut self.loader, workers);
    // The map answers for the dimension of its own generator, so it is
    // made anew with it (R526, R572).
    let map = FortressMap::new(Arc::clone(&generator));
    let map = std::mem::replace(&mut self.fortresses, map);
    let old = std::mem::replace(&mut self.generator, generator);
    self.sweep(workers, (as_saved, map, old));
    self.entities = EntityStore::new(c);
    self.block_entities = BlockEntities::new();
    self.spawner = NaturalSpawner::new();
    self.pending.clear();
    // R584: the lists of the chunk steps are those of the old world.
    self.work = LandWork::default();
    self.owed_marks.clear();
    self.woken.clear();
    // R618: it goes by the chunk position alone too.
    self.kept.clear();
    // R572: the lists are kept by chunk position alone, so an entry left
    // here would fill a cell of the other dimension.
    assert!(
      self.pending_chests.is_empty() && self.pending_arrows.is_empty(),
      "generated loot of {:?} is not filled at a change of dimension",
      self.dimension
    );
    self.save.set_dimension(to);
    self.dimension = to;
    // R693: by whatever way he comes there, and never after he has left.
    self.pearl_due = to == DimensionId::End;
    // R618: his place is one of `to` from here on.
    self.player.dreaming = to == DimensionId::Aether;
    if !self.player.dreaming {
      self.level.dream.now = None;
    }
    // R608: what sounds here stays behind, and its places and creatures
    // mean others there.
    self.audio.leave_places();
    // R605: before any land of the other side is asked for. The new world
    // and the new entity store get their wards and zones from its ships.
    self.fleet = Fleet::opened(&self.generator, to, &self.level.end);
    // R640: before any land of the End is asked for.
    self.open_story()?;
    // R617: every dream opens with the ship far out at the same place, and
    // with her chunks among the first that are asked for.
    self.far_ship = FarShip::default();
    self.target = None;
    self.travels += 1;
    // R619: the maps of the dream are read out of the files of all other
    // dimensions, so what he has left has to be there first (R704).
    self.lands_due = to == DimensionId::Aether;
    Ok(())
  }

  /// Closes an open menu, putting its loose items back in the inventory
  /// and dropping what does not fit. A villager gets its trades back first
  /// (R431), with the business reputation of the visit; the levels it earned
  /// rise in its own ticks, 40 after this (R573, R574).
  ///
  /// `Game::close_container` calls this, and so does the session wherever
  /// a menu ends without the player closing it: a change of dimension, a
  /// death, a target block that goes or unloads, and the end of the
  /// session (R572). APPROX: the spec names no rule for a screen that ends
  /// in one of these ways. In each of them a container is heard to shut
  /// (`hear_lid`; R612).
  pub(crate) fn close_menu(&mut self) {
    let Some(mut menu) = self.player.menu.take() else {
      return;
    };
    let c = self.world.content();
    if let Some(visit) = menu.take_trade() {
      let now = self.world.game_time;
      self
        .entities
        .end_trade(visit.trader, visit.list, visit.business, now);
    }
    let rest = menu.close(&mut self.player.inventory, c);
    let at = self.player.saved_feet();
    self.entities.drop_stacks(at, rest, &mut self.rng);
    self.hear_lid();
  }

  /// Step 2c: finishes a portal trip once the chunks around its focus are
  /// `Full`. A Nether trip lands in the nearest known portal that still
  /// stands, or in a new one built at the target (Spec 1.3.5). An End trip
  /// builds the arrival platform and lands on it (Spec 1.3.6, R392). A trip
  /// out of the End lands at the respawn point, or at the world spawn point
  /// when there is none (R539). The way into the dream ends in the bed of
  /// its house (R616), and the way home from it at the place where he wakes
  /// (R618). The ways to the stage of the dragon and to the harbour end as
  /// `land_on_stage` has it (R640).
  pub(super) fn finish_arrival(&mut self) -> Result<(), GameError> {
    let Some(arrival) = self.arrival.take() else {
      return Ok(());
    };
    self.drop_detour();
    let ring = if arrival.landing == Landing::NetherPortal
      && !arrival.candidates.is_empty()
    {
      CANDIDATE_RING
    } else {
      SITE_RING
    };
    if !self.ring_full(arrival.focus().chunk(), ring) {
      self.arrival = Some(arrival);
      return Ok(());
    }
    let landing = arrival.landing;
    match landing {
      Landing::NetherPortal => self.finish_nether_arrival(arrival),
      Landing::EndPlatform => {
        self.world.build_end_arrival(arrival.target);
        self.place_player(block_feet(arrival.target));
      }
      Landing::Paired(link) => {
        self.place_player(block_feet(arrival.target));
        self.face(link.yaw());
      }
      // R539 (design 13.5): a return from the End lands at the respawn
      // point and makes a fresh kit due there (R535); see `land_at_exit`.
      Landing::Spawn => self.land_at_exit(arrival)?,
      Landing::Dream => self.land_in_dream(),
      Landing::Wake(at, by_ship) => self.land_awake(at, by_ship)?,
      Landing::Stage | Landing::Quay => self.land_on_stage(landing),
    }
    Ok(())
  }

  /// Lands a Nether trip in the nearest known portal that still stands, or
  /// in a new portal built at the target (Spec 1.3.5, R249).
  fn finish_nether_arrival(&mut self, mut arrival: Arrival) {
    if let Some(&corner) = arrival.candidates.first() {
      match self.world.portal_frame_at(corner) {
        Some(frame) => self.land(frame),
        None => {
          self.forget_portal(self.dimension, corner);
          arrival.candidates.remove(0);
          self.arrival = Some(arrival);
          self.wait_at_focus();
        }
      }
      return;
    }
    let frame = self.world.create_portal(arrival.target, arrival.axis);
    self.remember_portal(self.dimension, frame.corner);
    self.land(frame);
  }

  /// Whether every chunk within `ring` of `centre` is `Full`. A chunk
  /// that is not loaded is not `Full`.
  pub(super) fn ring_full(&self, centre: ChunkPos, ring: i32) -> bool {
    (-ring..=ring).all(|dz| {
      (-ring..=ring)
        .all(|dx| self.is_full(ChunkPos::new(centre.x + dx, centre.z + dz)))
    })
  }

  /// Holds the player still at the arrival's focus while its chunks load.
  pub(super) fn wait_at_focus(&mut self) {
    let Some(arrival) = &self.arrival else {
      return;
    };
    let feet = block_feet(arrival.focus());
    self.place_player(feet);
  }

  /// Puts the player in the opening of `frame`, ending the trip.
  fn land(&mut self, frame: PortalFrame) {
    self.place_player(frame.arrival_feet());
  }

  /// Turns the player to `yaw` with no turn to animate (R538). The
  /// game owns the look the input carries, so the yaw is also left for
  /// `take_facing`. A landing out of the End turns him the same way
  /// (R572). The pitch stays the player's own.
  pub(super) fn face(&mut self, yaw: f32) {
    let body = &mut self.player.body;
    body.yaw = yaw;
    body.prev_yaw = yaw;
    self.facing = Some((yaw, None));
  }

  /// The yaw the last trip or respawn turned the player to, once: the
  /// game takes it into its look so that the next input keeps it (R538).
  /// With it comes the pitch of a respawn, which levels the look; a trip
  /// gives none (R572).
  pub fn take_facing(&mut self) -> Option<(f32, Option<f32>)> {
    self.facing.take()
  }

  /// Moves the player to `feet`, at rest: a glide ends and its rockets
  /// go out, or the first tick there would pull him on (R564).
  pub(super) fn place_player(&mut self, feet: Vec3) {
    self.player.end_glide();
    let body = &mut self.player.body;
    body.pos = feet;
    body.prev_pos = feet;
    body.velocity = Vec3::ZERO;
    body.fall_distance = 0.0;
    body.on_ground = false;
  }

  /// Records the portal of dimension `d` whose opening's corner is
  /// `corner`, once (Spec 1.3.5 (L157)).
  pub(super) fn remember_portal(
    &mut self,
    d: DimensionId,
    corner: BlockPos,
  ) {
    if !self.level.portals.contains(&(d, corner)) {
      self.level.portals.push((d, corner));
    }
  }

  /// Forgets a recorded portal that no longer stands.
  fn forget_portal(&mut self, d: DimensionId, corner: BlockPos) {
    self.level.portals.retain(|&entry| entry != (d, corner));
  }
}

/// Where a portal of `kind` leads from dimension `from`, or None when it
/// does nothing there. A Nether Portal leads to the other of the Overworld
/// and the Nether (Spec 1.3.1). An End Portal leads from the Overworld into
/// the End and from the End back to the Overworld (Spec 1.3.1, 1.3.6, R392).
/// An End Portal in the Nether leads to the End, as one in the Overworld
/// does: the sanctuary of the stronghold design holds one (design 13.4,
/// 13.5; R538). In the dream no portal leads anywhere, whatever a command
/// has set there (APPROX, R616).
///
/// # Panics
///
/// When `kind` is not a portal, outside the dream.
fn portal_destination(
  from: DimensionId,
  kind: BlockKind,
) -> Option<DimensionId> {
  match (kind, from) {
    (_, DimensionId::Aether) => None,
    (BlockKind::NetherPortal, _) => Some(from.portal_target()),
    (BlockKind::EndPortal, DimensionId::Overworld) => Some(DimensionId::End),
    (BlockKind::EndPortal, DimensionId::End) => Some(DimensionId::Overworld),
    (BlockKind::EndPortal, DimensionId::Nether) => Some(DimensionId::End),
    (other, _) => panic!("{other:?} is not a portal"),
  }
}

/// The fixed point an End Portal trip arrives at, where the feet stand on
/// the arrival platform (Spec 1.3.6 (L164), R392).
pub(super) fn end_arrival() -> BlockPos {
  BlockPos::new(END_ARRIVAL_X, END_ARRIVAL_Y, END_ARRIVAL_Z)
}

/// The feet of an entity standing in the middle of the block at `p`, on
/// its floor (APPROX, R392: the spec gives block coordinates, and the
/// centre column of the block is ours).
pub(super) fn block_feet(p: BlockPos) -> Vec3 {
  Vec3::new(f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5)
}

/// The position in `to` that `feet` in `from` leads to: x and z scaled
/// by the ratio of the coordinate scales, y kept, and the result held
/// inside the world limit and the destination's height range (Spec 1.3.5
/// (L155, L156)).
fn scaled_target(
  feet: Vec3,
  from: DimensionId,
  to: DimensionId,
) -> BlockPos {
  let ratio = from.dimension_type().coordinate_scale
    / to.dimension_type().coordinate_scale;
  let limit = f64::from(HORIZONTAL_LIMIT - BORDER_MARGIN);
  let x = (feet.x * ratio).clamp(-limit, limit).floor() as i32;
  let z = (feet.z * ratio).clamp(-limit, limit).floor() as i32;
  let h = to.dimension_type().heights;
  let top = h.max_y().min(h.min_y + h.logical_height - 1);
  let y = (feet.y.floor() as i32).clamp(h.min_y + 1, top - 1);
  BlockPos::new(x, y, z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{ArmorPiece, Content, ItemKind};
  use haiku_core::DimensionHeights;
  use haiku_items::{Hand, ItemStack};
  use haiku_player::{PlayerInput, PlayerTickContext, RespawnPoint};
  use haiku_world::Chunk;

  use super::*;
  use crate::session::stronghold_fixture::{
    open, reopen, scratch, stand,
  };

  /// One tick of the player of `s` alone, with `input`, as the session
  /// runs it. His events are dropped.
  fn player_tick(s: &mut Session, input: &PlayerInput) {
    let mut rng = Rng::new(564);
    let mut ctx = PlayerTickContext {
      world: &mut s.world,
      block_entities: &mut s.block_entities,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    s.player.tick(input, &mut ctx);
  }

  #[test]
  fn r392_an_end_portal_leads_from_the_overworld_to_the_end_and_back() {
    let from = DimensionId::Overworld;
    let into = portal_destination(from, BlockKind::EndPortal);
    assert_eq!(into, Some(DimensionId::End), "Spec 1.3.1");
    let out = portal_destination(DimensionId::End, BlockKind::EndPortal);
    assert_eq!(out, Some(DimensionId::Overworld), "the exit portal");
  }

  #[test]
  fn r538_an_end_portal_in_the_nether_leads_to_the_end() {
    // R392 pinned "does nothing" as a gap of the spec; the sanctuary of
    // the stronghold design (13.4, 13.5) stands on the Nether roof and
    // holds the End portal, so the gap is closed.
    let from = DimensionId::Nether;
    let to = portal_destination(from, BlockKind::EndPortal);
    assert_eq!(to, Some(DimensionId::End), "design 13.5");
  }

  #[test]
  fn r616_no_portal_leads_out_of_the_dream() {
    for kind in [BlockKind::NetherPortal, BlockKind::EndPortal] {
      assert_eq!(portal_destination(DimensionId::Aether, kind), None);
    }
  }

  #[test]
  fn r392_a_nether_portal_still_leads_between_the_two_dimensions() {
    let over = DimensionId::Overworld;
    let up = portal_destination(over, BlockKind::NetherPortal);
    assert_eq!(up, Some(DimensionId::Nether));
    let nether = DimensionId::Nether;
    let down = portal_destination(nether, BlockKind::NetherPortal);
    assert_eq!(down, Some(DimensionId::Overworld));
  }

  #[test]
  fn r392_the_end_arrival_is_100_50_0_with_feet_in_its_centre() {
    assert_eq!(end_arrival(), BlockPos::new(100, 50, 0));
    assert_eq!(block_feet(end_arrival()), Vec3::new(100.5, 50.0, 0.5));
  }

  #[test]
  fn r549_the_causeway_starts_beside_the_arrival_platform() {
    // The platform reaches 2 cells from the arrival column, and its
    // floor lies one layer under the feet (Spec 1.3.6 (L164), R392).
    let a = end_arrival();
    let head = haiku_gen::EndCauseway::head();
    assert_eq!(head, BlockPos::new(a.x - 3, a.y - 1, a.z));
  }

  #[test]
  fn spec_1_3_5_entering_the_nether_divides_x_and_z_by_8() {
    let feet = Vec3::new(800.5, 70.0, -163.0);
    let t = scaled_target(feet, DimensionId::Overworld, DimensionId::Nether);
    assert_eq!(t, BlockPos::new(100, 70, -21));
  }

  #[test]
  fn spec_1_3_5_leaving_the_nether_multiplies_by_8_and_keeps_y() {
    let feet = Vec3::new(12.25, 40.0, -3.5);
    let t = scaled_target(feet, DimensionId::Nether, DimensionId::Overworld);
    assert_eq!(t, BlockPos::new(98, 40, -28));
  }

  #[test]
  fn spec_1_1_2_a_target_stays_below_the_nether_travel_ceiling() {
    let feet = Vec3::new(0.0, 250.0, 0.0);
    let t = scaled_target(feet, DimensionId::Overworld, DimensionId::Nether);
    assert!(t.y < 128, "{t:?}");
  }

  #[test]
  fn spec_1_3_5_the_target_stays_inside_the_world_limit() {
    let feet = Vec3::new(29_999_990.0, 64.0, 0.0);
    let t = scaled_target(feet, DimensionId::Nether, DimensionId::Overworld);
    assert!(t.x < HORIZONTAL_LIMIT, "{t:?}");
  }

  #[test]
  fn r564_a_trip_silences_the_wind_of_a_glide() {
    // glide-1. The wind is at the level of a dive when the trip starts,
    // and the player is not ticked again until he lands.
    let dir = scratch("r564_wind");
    let mut s = open(&dir);
    s.wind = 0.9;
    s.travel(BlockPos::new(0, 64, 0), BlockKind::EndPortal)
      .expect("the trip starts");
    assert!(s.arriving(), "the other side loads");
    assert_eq!(s.dimension(), DimensionId::End);
    assert_eq!(s.wind, 0.0, "the wind plays on through the wait");
    drop(s);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r564_a_player_set_down_glides_no_more_and_no_rocket_pulls_him() {
    // glide-2. A sky of nine empty chunks, and in it a glider who has
    // lit a rocket of 40 ticks or more.
    let c = Content::get();
    let dir = scratch("r564_set_down");
    let mut s = open(&dir);
    for x in -1..=1 {
      for z in -1..=1 {
        let pos = ChunkPos::new(x, z);
        s.world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      }
    }
    *s.player.inventory.worn_mut(ArmorPiece::Chestplate) =
      Some(ItemStack::of(ItemKind::Elytra, 1, c));
    *s.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::FireworkRocket(3), 1, c));
    stand(&mut s, Vec3::new(0.5, 200.0, 0.5));
    let rest = PlayerInput::default();
    let jump = PlayerInput {
      jump: true,
      ..PlayerInput::default()
    };
    let fire = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    player_tick(&mut s, &rest);
    player_tick(&mut s, &jump);
    player_tick(&mut s, &fire);
    assert!(s.player.is_boosted(), "a glider with a rocket lit");
    // As a trip sets him down on the other side.
    let feet = Vec3::new(0.5, 150.0, 0.5);
    s.place_player(feet);
    assert!(!s.player.is_gliding(), "he glides on");
    assert!(!s.player.is_boosted(), "the rocket burns on");
    // His first tick there is a fall from rest, not a launch along the
    // look at 0.85 blocks a tick.
    player_tick(&mut s, &rest);
    assert!(!s.player.is_gliding());
    let v = s.player.body.velocity;
    assert!(v.horizontal_length() < 1e-6, "pulled along at {v:?}");
    let moved = (s.player.body.pos - feet).length();
    assert!(moved < 0.2, "moved by {moved}");
    drop(s);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_the_bath_makes_the_trip_of_the_exit_portal() {
    let bed = RespawnPoint::bed(BlockPos::new(200, 90, -40), 90.0);
    let anchor = RespawnPoint::anchor(BlockPos::new(8, 100, 8), 0.0);
    let spawn = BlockPos::new(0, 64, 0);
    for (point, to, target) in [
      (None, DimensionId::Overworld, spawn),
      (Some(bed), DimensionId::Overworld, bed.pos),
      (Some(anchor), DimensionId::Nether, anchor.pos),
    ] {
      let trip = |by_bath: bool| {
        let dir = scratch("r604_way_out");
        let mut s = open(&dir);
        s.switch_dimension(DimensionId::End).expect("the End opens");
        s.player.respawn = point;
        let gone = if by_bath {
          s.leave_end()
        } else {
          s.travel(BlockPos::new(0, 64, 0), BlockKind::EndPortal)
        };
        gone.expect("the trip starts");
        let out = (
          s.dimension(),
          s.arrival.clone().expect("the other side loads"),
          s.player.body.pos,
          s.player.respawn,
          s.portal_timer,
        );
        drop(s);
        std::fs::remove_dir_all(&dir).expect("scratch dir removed");
        out
      };
      let portal = trip(false);
      assert_eq!(trip(true), portal, "{point:?}");
      assert_eq!(portal.0, to, "{point:?}");
      assert_eq!(portal.1.landing, Landing::Spawn);
      assert_eq!(portal.1.target, target);
      assert_eq!(portal.3, point, "it is not lost and pays nothing");
    }
  }

  /// How far from the origin, in chunks, the test looks for a fortress.
  const FORTRESS_SEARCH: i32 = 64;

  /// A cell inside a piece of the first fortress that `map` holds within
  /// `FORTRESS_SEARCH` chunks of the origin, if it holds one.
  fn fortress_cell(map: &FortressMap) -> Option<BlockPos> {
    (-FORTRESS_SEARCH..=FORTRESS_SEARCH)
      .flat_map(|z| {
        (-FORTRESS_SEARCH..=FORTRESS_SEARCH)
          .map(move |x| ChunkPos::new(x, z))
      })
      .find_map(|chunk| {
        let sites = map.sites_near(chunk);
        let piece = sites.first()?.pieces()[0];
        Some(BlockPos::new(piece[0], piece[1], piece[2]))
      })
  }

  #[test]
  fn r572_the_fortress_map_follows_a_change_of_dimension() {
    let dir = scratch("r572_fortress");
    let mut session = open(&dir);
    assert_eq!(fortress_cell(&session.fortresses), None, "the Overworld");
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let cell = fortress_cell(&session.fortresses)
      .expect("a fortress stands near the origin of the Nether");
    assert!(session.fortresses.is_place(&session.world, cell));
    // A session that opens in the Nether forgets its fortresses at home.
    session.close().expect("the world is saved");
    let mut session = reopen(&dir);
    assert_eq!(session.dimension(), DimensionId::Nether);
    assert!(session.fortresses.is_place(&session.world, cell));
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens");
    assert!(!session.fortresses.is_place(&session.world, cell));
    session.close().expect("the world is saved");
  }
}
