//! Travel through portals: between the Overworld and the Nether through
//! Nether Portals (Spec 1.3.4, 1.3.5, R249), and between the Overworld and
//! the End through End Portals (Spec 1.3.6, R392).
//!
//! Only the player's dimension is loaded and simulated. A trip saves and
//! unloads every chunk of the old dimension, then builds the new one's
//! world, generator, workers, and entity stores; the shared clock,
//! weather, rules, and spawn carry over (APPROX, R249).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use haiku_content::BlockKind;
use haiku_core::{
  mix64, Axis, BlockPos, ChunkPos, DimensionId, Rng, Vec3, HORIZONTAL_LIMIT,
};
use haiku_gen::{FortressMap, Generator};
use haiku_items::BlockEntities;
use haiku_mobs::{EntityStore, NaturalSpawner};
use haiku_player::GameMode;
use haiku_world::{PortalFrame, World};

use super::{Session, WORLD_RNG_SALT};
use crate::arrival::{Arrival, Landing};
use crate::chunk_loader::ChunkLoader;
use crate::game_error::GameError;
use crate::perf_counter::Counter;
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
  pub fn portal_progress(&self) -> f32 {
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
    if self.arrival.is_some() || self.player.dead {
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
    // R539 (design 13.5): the way out of the End leads to the dimension
    // of the player's respawn point.
    let to = if from == DimensionId::End {
      self.exit_dimension()
    } else {
      to
    };
    let (landing, target, axis, candidates) = match kind {
      BlockKind::EndPortal if to == DimensionId::End => {
        (Landing::EndPlatform, end_arrival(), Axis::X, Vec::new())
      }
      BlockKind::EndPortal => {
        (Landing::Spawn, self.exit_target(), Axis::X, Vec::new())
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
    self.switch_dimension(to)?;
    // R564: the player is not ticked while the other side loads, so the
    // wind of a glide into the portal would play on at its last level.
    self.hush();
    self.arrival = Some(Arrival {
      target,
      axis,
      candidates,
      landing,
    });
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
      DimensionId::End => {
        panic!("the End has no portal search (Spec 1.3.6, R390)")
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
  /// # Errors
  ///
  /// `GameError::Save` when a write fails.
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
    self.close_menu();
    // R424: a sign being edited belongs to the dimension it was in.
    self.player.sign_edit = None;
    // R572: every chunk of this dimension is saved and dropped here, and
    // the light queue goes with the world, so its work is finished first.
    self.world.process_light(usize::MAX);
    self.save_all()?;
    let everything = self.world.chunk_positions();
    let records = self.capture_unloads(everything);
    let saved = records.len();
    self.save.save_chunks(records).map_err(GameError::Save)?;
    self.perf.add(Counter::ChunksSaved, saved as u64);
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
    self.world = world;
    let generator = Arc::new(Generator::for_dimension(to, seed, c));
    let workers = ChunkLoader::new(Arc::clone(&generator), self.threads);
    let old = std::mem::replace(&mut self.loader, workers);
    old.shutdown();
    // The map answers for the dimension of its own generator, so it is
    // made anew with it (R526, R572).
    self.fortresses = FortressMap::new(Arc::clone(&generator));
    self.generator = generator;
    self.entities = EntityStore::new(c);
    self.block_entities = BlockEntities::new();
    self.spawner = NaturalSpawner::new();
    self.pending.clear();
    // R572: the lists are kept by chunk position alone, so an entry left
    // here would fill a cell of the other dimension.
    assert!(
      self.pending_chests.is_empty() && self.pending_arrows.is_empty(),
      "generated loot of {:?} is not filled at a change of dimension",
      self.dimension
    );
    self.save.set_dimension(to);
    self.dimension = to;
    self.target = None;
    self.travels += 1;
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
  /// in one of these ways.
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
  }

  /// Step 2c: finishes a portal trip once the chunks around its focus are
  /// `Full`. A Nether trip lands in the nearest known portal that still
  /// stands, or in a new one built at the target (Spec 1.3.5). An End trip
  /// builds the arrival platform and lands on it (Spec 1.3.6, R392). A trip
  /// out of the End lands at the respawn point, or at the world spawn point
  /// when there is none (R539).
  pub(super) fn finish_arrival(&mut self) -> Result<(), GameError> {
    let Some(arrival) = self.arrival.take() else {
      return Ok(());
    };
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
/// 13.5; R538).
///
/// # Panics
///
/// When `kind` is not a portal.
fn portal_destination(
  from: DimensionId,
  kind: BlockKind,
) -> Option<DimensionId> {
  match (kind, from) {
    (BlockKind::NetherPortal, _) => Some(from.portal_target()),
    (BlockKind::EndPortal, DimensionId::Overworld) => Some(DimensionId::End),
    (BlockKind::EndPortal, DimensionId::End) => Some(DimensionId::Overworld),
    (BlockKind::EndPortal, DimensionId::Nether) => Some(DimensionId::End),
    (other, _) => panic!("{other:?} is not a portal"),
  }
}

/// The fixed point an End Portal trip arrives at, where the feet stand on
/// the arrival platform (Spec 1.3.6 (L164), R392).
fn end_arrival() -> BlockPos {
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
  use haiku_player::{PlayerInput, PlayerTickContext};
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
