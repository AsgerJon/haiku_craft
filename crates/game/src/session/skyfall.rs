//! The fall off the stage of the dragon: the one at its end, which is led to
//! the cloth at the harbour, and the net under its edge
//! (docs/dragon_design.md, 8.4 and 8.5; R640, R644). How fast he falls and
//! what brings him over the cloth is worked out in `crate::skyfall`.
//!
//! WHO IS HELD. The fall at the end of the stage is that of one who was over
//! it when she blew up, until he has landed: also after the act is over, for
//! one who has flown for a minute, and folds his wings then. The net under
//! the edge is for one whose last floor was the stage. For everybody else
//! the void is the void.
//!
//! `stand_at` is the one way in which the story sets him down.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId};
use haiku_core::{Aabb, BlockPos, DimensionId, DragonAct, Rgb, Vec3};
use haiku_gen::CellBox;
use haiku_items::ItemStack;
use haiku_player::Pose;
use haiku_world::SetBlockFlags;

use super::travel::block_feet;
use super::{block_centre, Session};
use crate::arrival::Landing;
use crate::skyfall::{after_air, led, ticks_down};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far round a place that is built up another one is looked for, in
/// blocks (section 4.4 of the design; APPROX, R644).
const ROOM_REACH: i32 = 8;

/// How deep under his feet a floor is felt for, in blocks (APPROX, R644).
const FLOOR_PROBE: f64 = 0.1;

/// The ring of chunks round a place that has to be `Full` before he falls on
/// or is set down in it: he may come down 8 blocks beside it.
const READY_RING: i32 = 1;

/// How far under his last floor he is caught, in blocks (section 8.5;
/// APPROX, R644).
const UNDER_HIS_FLOOR: f64 = 8.0;

/// The layers between which the picture turns white for one who falls off
/// the edge. At the lower one he stands at the arrival (section 8.5;
/// APPROX, R644). All rock of the stage ends over them.
const NET: (f64, f64) = (150.0, 128.0);

/// The lowest layer that belongs to the stage (section 4.2).
const LOWEST: f64 = 144.0;

/// The upright speed under which a body falls and does not only hop, in
/// blocks a tick (APPROX, R644): that of a fall of some two blocks.
const FALLING: f64 = -0.5;

/// The layer under which one is lost who has missed the harbour, on foot and
/// with wings (section 8.5; APPROX, R644). The quays lie at 72.
const LOST: (f64, f64) = (40.0, 0.0);

/// The ticks in which the picture turns white for one who is lost, and in
/// which it clears again (section 8.5; APPROX, R644).
const WHITE_TICKS: u32 = 10;

/// The points of health that the net under the edge costs, and those that it
/// leaves him at the least (section 8.5; APPROX, R644).
const NET_COSTS: (f32, f32) = (6.0, 1.0);

/// The colour of the picture for one who is caught.
const WHITE: Rgb = Rgb::from_hex(0xFFFFFF);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the fall needs from tick to tick (R640, R644). Runtime only.
#[derive(Debug, Default)]
pub(super) struct FallWatch {
  /// The ticks since he has landed, `None` for one who has not fallen.
  landed: Option<u32>,
  /// Whether he falls off the stage that is gone and has not landed yet.
  falls: bool,
  /// The layer of his last floor when that was the stage, and `None` when
  /// he stood, swam or was set down anywhere else.
  floor: Option<f64>,
  /// The ticks that he has been lost under the harbour.
  sinks: u32,
  /// How white the picture was at the last tick and is at this one.
  white: (f32, f32),
  /// The upright speed that the air alone would have left him for the next
  /// tick, while he falls.
  up: Option<f64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How white the picture is for one in the layer `y`, who began to vanish in
/// the layer `from` and is caught in the layer `to` under it.
fn white_between(y: f64, (from, to): (f64, f64)) -> f32 {
  ((from - y) / (from - to)).clamp(0.0, 1.0) as f32
}

// The fall at the end of the stage.
impl Session {
  /// Takes the fall up anew where the story opens: he falls on if the files
  /// have him in it. One whom they have over the stage has it for his last
  /// floor, and so has one who falls under it in this moment.
  pub(super) fn open_fall(&mut self) {
    let record = &self.level.dragon;
    let body = &self.player.body;
    let (high, falls) = (body.pos.y, body.velocity.y < FALLING);
    let on_stage = high >= LOWEST || (high > NET.1 && falls);
    let edge =
      record.stage_stands() && on_stage && self.is_over_stage(body.pos);
    self.skyfall = FallWatch {
      falls: record.act == DragonAct::Falling,
      floor: edge.then_some(high.max(NET.0)),
      ..FallWatch::default()
    };
  }

  /// Forgets the fall and the last floor: he leaves the End.
  pub(super) fn leave_fall(&mut self) {
    self.skyfall = FallWatch::default();
  }

  /// She has blown up. One who is over the stage in this moment falls from
  /// it, whether he flies or not, and so does one who has just gone over its
  /// edge. One who is anywhere else in the End does not, and nothing carries
  /// him away.
  pub(super) fn begin_to_fall(&mut self) {
    let feet = self.player.body.pos;
    let over = self.generator.stage_plan().holds(feet);
    self.skyfall.falls = over || self.skyfall.floor.is_some();
    self.skyfall.landed = None;
  }

  /// Last part of the tick step of the story: his fall is over in the tick
  /// in which he has landed.
  pub(super) fn follow_fall(&mut self) {
    let landed = self.skyfall.landed;
    self.skyfall.landed = landed.map(|ticks| ticks.saturating_add(1));
    if self.skyfall.falls && self.has_landed() {
      self.skyfall.falls = false;
      self.skyfall.landed = Some(0);
    }
  }

  /// Whether the land at the harbour has to stay loaded for one who falls,
  /// whatever the act is.
  pub(super) fn is_falling(&self) -> bool {
    self.skyfall.falls
  }

  /// Whether the stage was the last floor on which he stood.
  pub(super) fn comes_from_stage(&self) -> bool {
    self.skyfall.floor.is_some()
  }

  /// Forgets his last floor: he is on his way to another place.
  pub(super) fn forget_floor(&mut self) {
    self.skyfall.floor = None;
  }

  /// Whether his fall is led in this tick: he is in it, in no boat, on no
  /// floor, and does not fly.
  fn is_led(&self) -> bool {
    self.skyfall.falls
      && self.dimension == DimensionId::End
      && self.is_there()
      && self.player.vehicle.is_none()
      && !self.player.body.on_ground
      && !self.flies()
  }

  /// The pull on him here.
  pub(super) fn pull(&self) -> f64 {
    let gravity = self.player.body.params.gravity;
    self.world.dimension.pull(gravity)
  }

  /// Tick step right before the player moves: leads his fall to the cloth.
  /// It is not called while he is held still.
  ///
  /// Water and lava in the air would hold him up for minutes, so there he
  /// goes on as fast as the air would have him.
  pub(super) fn guide_fall(&mut self) {
    if !self.is_led() {
      self.skyfall.up = None;
      return;
    }
    let cloth = block_feet(self.generator.harbour_town().cloth());
    let pull = self.pull();
    // The place where he is seen: aboard a ship his own is in the docks.
    let here = self.place();
    let body = &mut self.player.body;
    let wet = body.in_water || body.in_lava;
    let dry = self.skyfall.up.filter(|_| wet);
    let up = dry.unwrap_or(body.velocity.y);
    let last = body.pos - body.prev_pos;
    body.velocity = led(cloth - here, last, up, pull);
    body.fall_distance = 0.0;
    self.skyfall.up = Some(after_air(body.velocity.y, pull));
  }

  /// Whether he hangs in the air of his fall, since the land under him or
  /// that round the cloth is not there yet. He is not ticked then: land that
  /// is not loaded is solid.
  pub(super) fn hangs(&self) -> bool {
    let cloth = || self.generator.harbour_town().cloth().chunk();
    self.is_led()
      && !(self.ring_full(self.player_chunk(), READY_RING)
        && self.ring_full(cloth(), READY_RING))
  }

  /// The ticks until he lands, while he falls. `None` for one who flies.
  pub(super) fn ticks_to_land(&self) -> Option<u32> {
    if !self.is_led() {
      return None;
    }
    let cloth = f64::from(self.generator.harbour_town().cloth().y);
    let body = &self.player.body;
    Some(ticks_down(body.pos.y - cloth, body.velocity.y, self.pull()))
  }

  /// The ticks since he has landed, for the score alone. It is not saved.
  pub(super) fn landed_since(&self) -> Option<u32> {
    self.skyfall.landed
  }
}

// The net.
impl Session {
  /// Tick step after `guide_fall`: remembers the last floor on which he
  /// stood, and sets him back when he has fallen off the edge.
  pub(super) fn catch_in_the_void(&mut self) {
    if self.dimension != DimensionId::End {
      return;
    }
    self.note_floor();
    let white = if self.skyfall.falls {
      self.catch_at_the_cloth()
    } else {
      self.catch_at_the_edge()
    };
    let (_, shown) = self.skyfall.white;
    let fading = shown - 1.0 / WHITE_TICKS as f32;
    self.skyfall.white = (shown, white.max(fading));
  }

  /// Whether the place `at` belongs to the stage, or lies right under it.
  fn is_over_stage(&self, at: Vec3) -> bool {
    let plan = self.generator.stage_plan();
    let high = f64::from(plan.middle().y);
    self.dimension == DimensionId::End
      && plan.holds(Vec3::new(at.x, high, at.z))
  }

  /// Whether he has left the stage downward, while it stands, and the net
  /// under its edge may have him in a moment. All of it stays loaded and
  /// drawn until then, or he would find himself before a loading screen and
  /// not on the arrival stone. A few blocks further down it is over: the
  /// land is asked for before the net catches him.
  pub(super) fn is_over_the_net(&self) -> bool {
    let at = self.player.body.pos;
    let (_, net) = NET;
    self.level.dragon.stage_stands()
      && self.comes_from_stage()
      && at.y > net - UNDER_HIS_FLOOR
      && self.is_over_stage(at)
  }

  /// Remembers whether the stage was his last floor: he stands or swims now.
  /// A boat, wings and flight are no floor.
  fn note_floor(&mut self) {
    let body = &self.player.body;
    let rests = body.on_ground || body.in_water;
    if rests && self.player.vehicle.is_none() && !self.flies() {
      let on_stage = self.generator.stage_plan().holds(body.pos);
      self.skyfall.floor = on_stage.then_some(body.pos.y);
    }
  }

  /// The net under the edge of the stage, while it stands: sets one down at
  /// the arrival whose last floor it was and who has fallen from it. Returns
  /// how white the picture is.
  ///
  /// With wings one passes it. Who has missed the harbour then is caught
  /// under it.
  fn catch_at_the_edge(&mut self) -> f32 {
    let stands = self.level.dragon.stage_stands();
    let Some(floor) = self.skyfall.floor.filter(|_| stands) else {
      return 0.0;
    };
    let body = &self.player.body;
    let (high, before) = (body.pos.y, body.prev_pos.y);
    if high >= floor - UNDER_HIS_FLOOR || !self.is_there() || self.flies() {
      return 0.0;
    }
    let (from, net) = NET;
    let (lost, _) = LOST;
    let passes = before > net && high <= net;
    if passes || high < lost {
      self.pay_the_net();
      let arrival = self.generator.stage_plan().arrival();
      self.set_down(Landing::Stage, arrival);
      return 1.0;
    }
    if high > net {
      white_between(high, NET)
    } else {
      white_between(high, (lost + from - net, lost))
    }
  }

  /// Takes the points that the net costs, but never the last one. In her end
  /// and in Creative it costs nothing.
  fn pay_the_net(&mut self) {
    let player = &mut self.player;
    if player.spared || player.abilities.invulnerable {
      return;
    }
    let (points, last) = NET_COSTS;
    let left = (player.health - points).max(last);
    player.health = player.health.min(left);
  }

  /// The net under the harbour, for one who falls from the stage that is
  /// gone and has missed all land: after `WHITE_TICKS` he stands on the
  /// cloth. Returns how white the picture is.
  fn catch_at_the_cloth(&mut self) -> f32 {
    let (on_foot, on_wings) = LOST;
    let low = if self.flies() { on_wings } else { on_foot };
    let body = &self.player.body;
    let lost = self.is_there() && !body.on_ground && body.pos.y < low;
    self.skyfall.sinks = if lost { self.skyfall.sinks + 1 } else { 0 };
    if self.skyfall.sinks >= WHITE_TICKS {
      self.skyfall.sinks = 0;
      let cloth = self.generator.harbour_town().cloth();
      self.set_down(Landing::Quay, cloth);
      return 1.0;
    }
    self.skyfall.sinks as f32 / WHITE_TICKS as f32
  }

  /// Sets him down in the cell `cell`, as a trip with this `landing` ends:
  /// at once when the land is there, and else behind the loading screen.
  ///
  /// Before that a save begins, as before every trip, since none does while
  /// an `Arrival` waits (R572): whoever quits there would lose all since the
  /// last one. It goes on in the wait. He is at the place where he shall
  /// stand by then, so the files have him there, and nothing that waits for
  /// the cloth falls after him into the void (`drop_waiting`).
  fn set_down(&mut self, landing: Landing, cell: BlockPos) {
    self.player.leave_boat(&self.world);
    self.place_player(block_feet(cell));
    if self.ring_full(cell.chunk(), READY_RING) {
      self.land_on_stage(landing);
    } else {
      self.begin_save();
      self.wait_for(landing, cell);
    }
  }

  /// The white over the picture of one who falls off the edge, and how much
  /// of it (`veil`).
  pub(super) fn catch_veil(&self, partial: f32) -> Option<(Rgb, f32)> {
    let (before, now) = self.skyfall.white;
    let amount = before + (now - before) * partial;
    (amount > 0.0).then_some((WHITE, amount.min(1.0)))
  }
}

// Setting him down.
impl Session {
  /// Sets him down in the cell `cell`, at rest: the one way in which the
  /// story does so (section 4.4 of the design; R644). He is set out of a
  /// boat first.
  ///
  /// If his body does not fit there, since he has built there himself, he
  /// comes to stand in the nearest free place within `ROOM_REACH` blocks.
  /// Is there none, the two cells are cleared and drop what they were.
  ///
  /// The land round `cell` has to be loaded: what is not counts as solid.
  pub(super) fn stand_at(&mut self, cell: BlockPos) {
    self.player.leave_boat(&self.world);
    let place = if self.has_room(cell) {
      Some(cell)
    } else {
      self.room_near(cell)
    };
    if place.is_none() {
      self.make_room(cell);
    }
    let feet = block_feet(place.unwrap_or(cell));
    self.place_player(feet);
    // The block under the crosshair was one of the other place.
    self.target = None;
    let on_stage = self.dimension == DimensionId::End
      && self.generator.stage_plan().holds(feet);
    self.skyfall.floor = on_stage.then_some(feet.y);
  }

  /// Whether a standing body fits into the cell `cell` and the one over it.
  fn has_room(&self, cell: BlockPos) -> bool {
    let (width, height, _) = Pose::Standing.size();
    let body = Aabb::of_body(block_feet(cell), width, height);
    self.world.collisions(body).is_empty()
  }

  /// The nearest cell within `ROOM_REACH` blocks of `cell` in which one can
  /// stand: with room and a floor, and neither in a fluid nor in fire nor in
  /// a portal, which would lead him on.
  fn room_near(&self, cell: BlockPos) -> Option<BlockPos> {
    let BlockPos { x, y, z } = cell;
    let round = CellBox::new([x, y, z], [x, y, z]).expand(ROOM_REACH);
    let most = i64::from(ROOM_REACH * ROOM_REACH);
    let mut near: Vec<BlockPos> = round
      .cells()
      .filter(|at| at.distance_sq(cell) <= most)
      .collect();
    near.sort_by_key(|at| (at.distance_sq(cell), at.y, at.z, at.x));
    near.into_iter().find(|at| {
      let feels = Vec3::new(0.0, -FLOOR_PROBE, 0.0);
      let (width, height, _) = Pose::Standing.size();
      let under = Aabb::of_body(block_feet(*at) + feels, width, height);
      self.is_harmless(*at)
        && self.is_harmless(at.add(0, 1, 0))
        && self.has_room(*at)
        && !self.world.collisions(under).is_empty()
    })
  }

  /// Whether the cell `at` is loaded and holds no fluid, no fire and no
  /// portal.
  fn is_harmless(&self, at: BlockPos) -> bool {
    let Some(state) = self.world.block(at) else {
      return false;
    };
    let kind = self.world.content().blocks.kind_of(state);
    let leads_on = matches!(
      kind,
      BlockKind::EndPortal | BlockKind::NetherPortal | BlockKind::Fire
    );
    !leads_on && self.world.fluid(at).is_none()
  }

  /// Clears the cell `cell` and the one over it, as far as they are loaded.
  /// Each drops its block, and what lay in it.
  fn make_room(&mut self, cell: BlockPos) {
    let c = self.world.content();
    for at in [cell, cell.add(0, 1, 0)] {
      let Some(state) = self.world.block(at) else {
        continue;
      };
      if state == BlockStateId::AIR {
        continue;
      }
      self.lose_entry(at);
      self
        .world
        .set_block(at, BlockStateId::AIR, SetBlockFlags::DEFAULT)
        .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
      if let Some(item) = c.items.block_item(c.blocks.block_of(state)) {
        let stack = ItemStack::new(item, 1, c);
        let middle = block_centre(at);
        self
          .entities
          .drop_stacks(middle, vec![stack], &mut self.rng);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::f64::consts::TAU;
  use std::path::Path;

  use haiku_content::{ArmorPiece, Content, ItemKind, RockKind};
  use haiku_core::{ChunkPos, DimensionHeights, EndGate, EntityId};
  use haiku_gen::StagePlan;
  use haiku_mobs::EntityKind;
  use haiku_player::{GameMode, PlayerInput};
  use haiku_world::{Chunk, ChunkStatus};

  use super::super::stage_fixture::{
    begin, chest_with, in_the_end, kind, load, put, read, round, story_tick,
    story_ticks,
  };
  use super::super::stronghold_fixture::{open, reopen, scratch, stand};
  use super::super::travel::end_arrival;
  use super::*;

  /// The cell in which he shall stand, in the middle of the loaded land.
  const GOAL: BlockPos = BlockPos::new(8, 70, 8);

  /// The nine empty chunks round the origin, `Full`, with a floor of stone
  /// of 21 by 21 under `GOAL`.
  fn floor(session: &mut Session) {
    let c = Content::get();
    for x in -1..=1 {
      for z in -1..=1 {
        let pos = ChunkPos::new(x, z);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        chunk.status = ChunkStatus::Full;
        session.world.insert_chunk(chunk);
      }
    }
    let stone = BlockKind::Rock(RockKind::Stone);
    let state = c.blocks.default_state(stone);
    fill(session, [-2, 69, -2], [18, 69, 18], state);
  }

  /// Writes `state` into every cell from `lo` to `hi`.
  fn fill(
    session: &mut Session,
    lo: [i32; 3],
    hi: [i32; 3],
    state: BlockStateId,
  ) {
    for at in CellBox::new(lo, hi).cells() {
      session
        .world
        .set_block(at, state, SetBlockFlags::RAW)
        .expect("the chunk is loaded");
    }
  }

  /// Where his feet are.
  fn feet(session: &Session) -> BlockPos {
    BlockPos::containing(session.player.body.pos)
  }

  #[test]
  fn r644_he_is_set_down_where_there_is_room_for_him() {
    let c = Content::get();
    let dir = scratch("r644_stand_at");
    let mut session = open(&dir);
    floor(&mut session);
    let stone =
      c.blocks.default_state(BlockKind::Rock(RockKind::Cobblestone));
    session.player.body.velocity = Vec3::new(1.0, -2.0, 0.0);
    session.stand_at(GOAL);
    assert_eq!(session.player.body.pos, block_feet(GOAL));
    assert_eq!(session.player.body.velocity, Vec3::ZERO);
    // A pillar of his where he shall stand: he stands beside it, and it
    // stays. With lava on one side he does not come down there.
    fill(&mut session, [8, 70, 8], [8, 75, 8], stone);
    let lava = c.blocks.default_state(BlockKind::Lava);
    fill(&mut session, [8, 70, 7], [8, 70, 7], lava);
    session.stand_at(GOAL);
    assert_eq!(feet(&session), BlockPos::new(7, 70, 8));
    assert_eq!(session.world.block(GOAL), Some(stone));
    // Over a hole he is set down all the same, for his body fits.
    fill(&mut session, [8, 69, 8], [8, 75, 8], BlockStateId::AIR);
    session.stand_at(GOAL);
    assert_eq!(feet(&session), GOAL);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_place_that_is_walled_in_is_cleared_and_drops_its_blocks() {
    let c = Content::get();
    let dir = scratch("r644_walled_in");
    let mut session = open(&dir);
    floor(&mut session);
    let kind = BlockKind::Rock(RockKind::Cobblestone);
    let stone = c.blocks.default_state(kind);
    fill(&mut session, [-3, 60, -3], [19, 82, 19], stone);
    session.stand_at(GOAL);
    assert_eq!(feet(&session), GOAL);
    for up in 0..3 {
      let state = session.world.block(GOAL.add(0, up, 0));
      let want = if up < 2 { BlockStateId::AIR } else { stone };
      assert_eq!(state, Some(want), "{up} up");
    }
    let dropped = session
      .entities
      .ids()
      .into_iter()
      .filter(|id| {
        let thing = session.entities.get(*id).expect("it is listed");
        matches!(&thing.kind, EntityKind::Item(item)
          if item.stack.def(c).kind == ItemKind::Block(kind))
      })
      .count();
    assert_eq!(dropped, 2, "one of each cell");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// A session in the End from which the stage has gone, its plan, and the
  /// cloth. The land within `reach` chunks of the middle of the stage and
  /// round the cloth is loaded, and it is bare but for a floor of stone
  /// under the cloth.
  fn under_an_empty_sky(
    dir: &Path,
    reach: i32,
  ) -> (Session, StagePlan, BlockPos) {
    let (mut session, plan) = in_the_end(dir);
    let cloth = session.generator.harbour_town().cloth();
    begin(&mut session, DragonAct::Gone);
    load(&mut session, round(plan.middle(), reach));
    load(&mut session, round(cloth, READY_RING));
    let stone = BlockKind::Rock(RockKind::Stone);
    let [x, y, z] = [cloth.x, cloth.y - 1, cloth.z];
    let ground = CellBox::new([x - 8, y, z - 8], [x + 8, y, z + 8]);
    for at in ground.cells() {
      put(&mut session, at, stone);
    }
    (session, plan, cloth)
  }

  /// She blows up, and he falls with `input` until the act is over. Returns
  /// the ticks that it took.
  fn blow_up(session: &mut Session, input: &PlayerInput) -> u32 {
    begin(session, DragonAct::Falling);
    let mut ticks = 0;
    while session.level.dragon.act == DragonAct::Falling {
      story_tick(session, input);
      ticks += 1;
      let at = session.player.body.pos;
      assert!(ticks < 400, "he hangs in the air at {at:?}");
    }
    ticks
  }

  /// Panics unless he stands on the cloth, unhurt.
  fn has_come_down(session: &Session, cloth: BlockPos, what: &str) {
    let body = &session.player.body;
    let way = body.pos - block_feet(cloth);
    let away = way.horizontal_length();
    assert!(away < 4.0, "{what}: {away} blocks beside it");
    assert!(way.y.abs() < 1e-6 && body.on_ground, "{what}: {way:?}");
    let player = &session.player;
    assert_eq!(player.health, player.max_health(), "{what}: it costs him");
    assert!(!player.spared, "{what}: from now on it would");
    assert!(session.landed_since().is_some(), "{what}");
  }

  /// A cell near the eastern edge of the island in which he can stand, and
  /// one beyond it, over the void.
  fn edge_of(plan: &StagePlan) -> (BlockPos, BlockPos) {
    let BlockPos { x, z, .. } = plan.middle().add(0, 0, 5);
    let out = (0..)
      .find(|by| plan.ground(x + by, z).is_none())
      .expect("the island has an end");
    let ground = plan.ground(x + out - 2, z).expect("it begins before it");
    (
      BlockPos::new(x + out - 2, ground, z),
      BlockPos::new(x + out + 4, ground, z),
    )
  }

  /// Moves him to `feet`, where nothing is under him.
  fn hold_over(session: &mut Session, feet: Vec3) {
    stand(session, feet);
    session.player.body.on_ground = false;
  }

  #[test]
  fn r644_from_60_places_he_comes_down_on_the_cloth_unhurt() {
    let dir = scratch("r644_60_places");
    let (mut session, plan, cloth) = under_an_empty_sky(&dir, 11);
    let middle = block_feet(plan.middle());
    for far in [15.0, 45.0, 75.0, 105.0, 134.0] {
      for turn in 0..12 {
        let turn = f64::from(turn) * TAU / 12.0;
        let way = Vec3::new(turn.cos(), 0.0, turn.sin()) * far;
        stand(&mut session, middle + way);
        let ticks = blow_up(&mut session, &PlayerInput::default());
        let what = format!("from {way:?}");
        assert!((280..=310).contains(&ticks), "{what}: {ticks} ticks");
        has_come_down(&session, cloth, &what);
      }
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_neither_boat_nor_water_nor_his_feet_keep_him_from_the_cloth() {
    let dir = scratch("r644_falls_anyhow");
    let (mut session, _, cloth) = under_an_empty_sky(&dir, 0);
    // One who runs all the way is up to 15 blocks beside the cloth before he
    // is brought back to it, and hangs where the land beside him is missing.
    load(&mut session, round(cloth, 3));
    let from = block_feet(cloth.add(0, 127, 0));
    for how in ["a boat", "Creative", "running", "a waterfall"] {
      stand(&mut session, from);
      let mut input = PlayerInput::default();
      match how {
        "a boat" => {
          session.player.vehicle = Some(EntityId(99));
          session.player.body.on_ground = true;
        }
        "Creative" => session.player.set_game_mode(GameMode::Creative),
        "running" => input.forward = 1.0,
        _ => {
          // His own, high in the air where the island was.
          let low = cloth.add(-2, 77, -2);
          let lo = [low.x, low.y, low.z];
          let hi = [low.x + 4, low.y + 19, low.z + 4];
          for at in CellBox::new(lo, hi).cells() {
            put(&mut session, at, BlockKind::Water);
          }
        }
      }
      let ticks = blow_up(&mut session, &input);
      assert!((280..=310).contains(&ticks), "{how}: {ticks} ticks");
      has_come_down(&session, cloth, how);
      assert_eq!(session.player.vehicle, None, "{how}");
      session.player.set_game_mode(GameMode::Survival);
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_who_opens_his_wings_flies_and_is_led_again_without_them() {
    let dir = scratch("r644_wings");
    let (mut session, plan, cloth) = under_an_empty_sky(&dir, 6);
    stand(&mut session, block_feet(plan.middle().add(10, 0, 10)));
    begin(&mut session, DragonAct::Falling);
    story_ticks(&mut session, 100);
    let left = session.ticks_to_land().expect("he falls");
    assert!((190..210).contains(&left), "{left} ticks");
    let wings = ItemStack::of(ItemKind::Elytra, 1, Content::get());
    *session.player.inventory.worn_mut(ArmorPiece::Chestplate) = Some(wings);
    let jump = PlayerInput {
      jump: true,
      ..PlayerInput::default()
    };
    story_tick(&mut session, &jump);
    assert!(session.player.is_gliding(), "the wings carry him");
    let before = session.player.body.velocity;
    session.guide_fall();
    assert_eq!(session.player.body.velocity, before, "nobody leads him");
    assert_eq!(session.ticks_to_land(), None);
    story_ticks(&mut session, 20);
    assert!(session.player.is_gliding());
    assert_eq!(session.level.dragon.act, DragonAct::Falling);
    // They fail him, and the way to the cloth has him again.
    *session.player.inventory.worn_mut(ArmorPiece::Chestplate) = None;
    let mut ticks = 0;
    while session.level.dragon.act == DragonAct::Falling {
      story_ticks(&mut session, 1);
      ticks += 1;
      assert!(ticks < 400, "he is at {:?}", session.player.body.pos);
    }
    has_come_down(&session, cloth, "with wings");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_he_hangs_where_he_was_until_the_land_of_the_cloth_is_there() {
    let dir = scratch("r644_hangs");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::Gone);
    let from = plan.middle().add(120, 0, -100);
    load(&mut session, round(from, READY_RING));
    stand(&mut session, block_feet(from));
    begin(&mut session, DragonAct::Falling);
    story_ticks(&mut session, 5);
    assert!(session.hangs());
    assert_eq!(session.player.body.pos, block_feet(from));
    assert_eq!(session.level.dragon.clock, 5, "the clock runs on");
    let cloth = session.generator.harbour_town().cloth();
    load(&mut session, round(cloth, READY_RING));
    assert!(!session.hangs());
    story_ticks(&mut session, 1);
    let up = session.player.body.pos.y - f64::from(from.y);
    assert!(up > 3.0, "she throws him up now: {up}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_quit_at_every_7th_tick_of_the_fall_changes_nothing() {
    let dir = scratch("r644_quits_in_the_air");
    let (mut session, _, cloth) = under_an_empty_sky(&dir, 0);
    stand(&mut session, block_feet(cloth.add(0, 127, 0)));
    begin(&mut session, DragonAct::Falling);
    let mut ticks = 0_u32;
    while session.level.dragon.act == DragonAct::Falling {
      story_ticks(&mut session, 1);
      ticks += 1;
      assert!(ticks < 400, "he is at {:?}", session.player.body.pos);
      let falls = session.level.dragon.act == DragonAct::Falling
        && !session.player.body.on_ground;
      if !falls || !ticks.is_multiple_of(7) {
        continue;
      }
      let land = session.world.chunk_positions();
      let at = session.player.body.pos;
      session.close().expect("the world is saved");
      session = reopen(&dir);
      let record = &session.level.dragon;
      assert_eq!((record.act, record.clock), (DragonAct::Falling, ticks));
      assert_eq!(session.player.body.pos, at);
      story_ticks(&mut session, 1);
      ticks += 1;
      assert!(session.hangs(), "until his land is there");
      assert_eq!(session.player.body.pos, at);
      for pos in land {
        read(&mut session, pos);
      }
    }
    assert!(ticks > 280, "{ticks} ticks");
    has_come_down(&session, cloth, "in bits");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_who_falls_off_the_edge_stands_at_the_arrival_again() {
    let dir = scratch("r644_edge");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::Circling);
    let arrival = plan.arrival();
    load(&mut session, round(arrival, READY_RING));
    let (edge, beyond) = edge_of(&plan);
    let hole = plan.middle().add(20, 0, 20);
    let land = [edge, beyond, hole].map(BlockPos::chunk);
    load(&mut session, land);
    // A shaft of his through the island, down to the last stone.
    let mut last = hole;
    while kind(&session, last.add(0, -1, 0)) != BlockKind::Air {
      last = last.add(0, -1, 0);
      put(&mut session, last, BlockKind::Air);
    }
    put(&mut session, last, BlockKind::Dirt);
    let full = session.player.max_health();
    for shaft in [false, true] {
      let floor = if shaft { last.add(0, 1, 0) } else { edge };
      session.player.health = full;
      stand(&mut session, block_feet(floor));
      story_ticks(&mut session, 20);
      let noted = session.skyfall.floor;
      assert_eq!(noted, Some(f64::from(floor.y)), "shaft: {shaft}");
      assert_eq!(session.catch_veil(1.0), None);
      if shaft {
        put(&mut session, last, BlockKind::Air);
      } else {
        hold_over(&mut session, block_feet(beyond));
      }
      let mut whites: Vec<f32> = Vec::new();
      while whites.last() != Some(&1.0) {
        story_ticks(&mut session, 1);
        whites.extend(session.catch_veil(1.0).map(|(_, amount)| amount));
        let at = session.player.body.pos;
        assert!(at.y > 100.0, "nothing holds him at {at:?}: {shaft}");
      }
      let at = session.player.body.pos;
      assert!((at - block_feet(arrival)).length() < 1e-6, "{at:?}");
      assert_eq!(session.player.health, full - 6.0, "shaft: {shaft}");
      assert!(!session.arriving(), "the land of the arrival is there");
      assert!(whites.len() > 2 && whites[0] < 0.9, "{whites:?}");
      assert!(whites.windows(2).all(|two| two[0] < two[1]), "{whites:?}");
      story_ticks(&mut session, 15);
      assert_eq!(session.catch_veil(1.0), None, "he sees again");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_net_never_takes_the_last_point() {
    let dir = scratch("r644_last_point");
    let mut session = open(&dir);
    for (before, after) in [(20.0, 14.0), (6.5, 1.0), (3.0, 1.0), (0.5, 0.5)]
    {
      session.player.health = before;
      session.pay_the_net();
      assert_eq!(session.player.health, after, "from {before}");
    }
    session.player.health = 9.0;
    session.player.spared = true;
    session.pay_the_net();
    session.player.spared = false;
    session.player.set_game_mode(GameMode::Creative);
    session.pay_the_net();
    assert_eq!(session.player.health, 9.0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_for_one_whose_floor_was_not_the_stage_the_void_is_the_void() {
    // From a quay in layer 72, and from a house of his under the island.
    let dir = scratch("r644_void");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::Angry);
    load(&mut session, round(plan.arrival(), READY_RING));
    let (edge, beyond) = edge_of(&plan);
    load(&mut session, [edge.chunk(), beyond.chunk()]);
    for floor in [71, 119] {
      let under = BlockPos { y: floor, ..edge };
      put(&mut session, under, BlockKind::Dirt);
      stand(&mut session, block_feet(under.add(0, 1, 0)));
      story_ticks(&mut session, 2);
      assert!(session.player.body.on_ground);
      assert_eq!(session.skyfall.floor, None, "{floor}");
      let beside = block_feet(BlockPos { y: floor + 1, ..beyond });
      hold_over(&mut session, beside);
      let mut ticks = 0;
      while session.player.body.pos.y > 20.0 {
        story_ticks(&mut session, 1);
        ticks += 1;
        assert!(ticks < 200, "he is held at {:?}", session.player.body.pos);
        assert_eq!(session.catch_veil(1.0), None);
      }
      assert!((session.player.body.pos.x - beside.x).abs() < 1e-6);
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_with_wings_one_passes_the_net_and_without_them_not_the_last_one() {
    let dir = scratch("r644_passes");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::Angry);
    load(&mut session, round(plan.arrival(), READY_RING));
    let beside = block_feet(plan.middle().add(150, 0, 0));
    // One step from the layer `from` to the layer `to`, off the edge.
    // Returns whether he is still there after it.
    let step = |session: &mut Session, from: f64, to: f64, flies: bool| {
      hold_over(session, Vec3::new(beside.x, to, beside.z));
      session.player.body.prev_pos.y = from;
      session.player.abilities.flying = flies;
      session.skyfall.floor = Some(200.0);
      session.catch_in_the_void();
      session.player.body.pos.y == to
    };
    assert!(!step(&mut session, 129.0, 127.5, false));
    assert!(step(&mut session, 129.0, 127.5, true));
    assert!(step(&mut session, 100.0, 99.0, false), "he missed it once");
    assert!(step(&mut session, 41.0, 39.0, true), "he still flies");
    assert!(!step(&mut session, 41.0, 39.0, false), "his wings fail him");
    // Nor is there a net for one who has only stepped down.
    assert!(step(&mut session, 194.0, 193.0, false));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_who_misses_the_harbour_in_the_fall_stands_on_the_cloth() {
    let dir = scratch("r644_misses");
    let (mut session, plan, cloth) = under_an_empty_sky(&dir, 0);
    let from = block_feet(plan.middle());
    stand(&mut session, from);
    begin(&mut session, DragonAct::Falling);
    session.tick_story();
    assert!(session.is_falling());
    for (layer, flies) in [(39.0, false), (-1.0, true)] {
      session.player.abilities.flying = flies;
      let low = Vec3::new(from.x + 300.0, layer, from.z);
      hold_over(&mut session, low);
      for tick in 1..=WHITE_TICKS {
        assert_eq!(session.player.body.pos, low, "in tick {tick}");
        session.catch_in_the_void();
      }
      assert_eq!(session.player.body.pos, block_feet(cloth), "{layer}");
      assert_eq!(session.player.health, session.player.max_health());
      assert_eq!(session.catch_veil(1.0), Some((WHITE, 1.0)));
    }
    // One who glides is no more lost in layer 10 than over the quays.
    let low = Vec3::new(from.x + 300.0, 10.0, from.z);
    hold_over(&mut session, low);
    for _ in 0..3 * WHITE_TICKS {
      session.catch_in_the_void();
    }
    assert_eq!(session.player.body.pos, low);
    // Without the land of the cloth he waits for it.
    session.player.abilities.flying = false;
    session
      .world
      .remove_chunk(cloth.chunk())
      .expect("it was loaded");
    for _ in 0..WHITE_TICKS {
      session.catch_in_the_void();
    }
    let trip = session.arrival.as_ref().expect("he is on his way");
    assert_eq!((trip.landing, trip.target), (Landing::Quay, cloth));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_stage_stays_loaded_and_drawn_until_the_net_has_him() {
    let dir = scratch("r644_over_the_net");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::Circling);
    session.render_distance = 6;
    let beside = plan.middle().add(148, 0, 0);
    for (floor, layer, stays) in [
      (Some(200.0), 150, true),
      (Some(200.0), 143, true),
      // The land of the tick in which the net has him is asked for first.
      (Some(200.0), 126, true),
      // Who has passed it is gone, and he comes by from the harbour.
      (Some(200.0), 119, false),
      (None, 143, false),
    ] {
      hold_over(&mut session, block_feet(BlockPos { y: layer, ..beside }));
      session.skyfall.floor = floor;
      let rects = session.story_rects();
      let land = plan.chunks();
      let mut land = land.iter();
      let kept = land.all(|pos| rects.iter().any(|r| r.contains(*pos)));
      let drawn = if stays { 16 } else { 6 };
      let what = format!("in layer {layer}, last floor {floor:?}");
      assert_eq!((kept, session.drawn_distance()), (stays, drawn), "{what}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_he_is_spared_on_the_way_down_from_her_end_and_not_elsewhere() {
    let dir = scratch("r644_spared_down");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::ByHand);
    let beside = plan.middle().add(150, 0, 0);
    for (floor, layer, spared) in [
      (Some(200.0), 190, true),
      // Under the stage, where the net or a quay is still to come.
      (Some(200.0), 127, true),
      (Some(200.0), 45, true),
      // He has stood on a quay since then, and has stepped off it.
      (None, 60, false),
      (None, -20, false),
    ] {
      hold_over(&mut session, block_feet(BlockPos { y: layer, ..beside }));
      session.skyfall.floor = floor;
      session.tick_story();
      let what = format!("in layer {layer}, last floor {floor:?}");
      assert_eq!(session.player.spared, spared, "{what}");
      assert_eq!(session.level.dragon.act, DragonAct::ByHand, "{what}");
    }
    // Once she has blown up he is, wherever he is.
    begin(&mut session, DragonAct::Falling);
    session.tick_story();
    assert!(session.player.spared);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_trip_through_a_gate_is_no_fall_from_the_stage() {
    let dir = scratch("r644_gate_is_no_fall");
    let (mut session, _) = in_the_end(&dir);
    begin(&mut session, DragonAct::Circling);
    load(&mut session, round(end_arrival(), 2));
    session.skyfall.floor = Some(208.0);
    session.take_gate(EndGate::Old).expect("the disk takes it");
    assert!(session.arriving());
    assert_eq!(session.skyfall.floor, None);
    // The platform lies 158 layers under the floor that he came from.
    session.finish_arrival().expect("nothing is read");
    assert!(!session.arriving());
    for _ in 0..3 {
      session.catch_in_the_void();
      assert_eq!(session.catch_veil(1.0), None, "he sees where he is");
    }
    assert_eq!(session.player.body.pos, block_feet(end_arrival()));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_whoever_quits_while_the_net_sets_him_down_loses_nothing() {
    let dir = scratch("r644_net_saves");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::Circling);
    let at = plan.middle().add(5, 0, 5);
    load(&mut session, [at.chunk()]);
    stand(&mut session, block_feet(at.add(1, 0, 0)));
    session.save_all().expect("saved with the diamond in no chest");
    put(&mut session, at, BlockKind::Chest);
    let chest = chest_with(ItemKind::Diamond);
    session.block_entities.insert(at, chest.clone());
    // He falls, and the land of the arrival is not there.
    session.set_down(Landing::Stage, plan.arrival());
    assert!(session.arriving() && session.is_saving());
    session.close().expect("the world is saved");
    let mut again = reopen(&dir);
    assert!(!again.arriving());
    let feet = again.player.body.pos;
    assert_eq!(feet, block_feet(plan.arrival()), "he is where he shall be");
    read(&mut again, at.chunk());
    assert_eq!(kind(&again, at), BlockKind::Chest);
    assert_eq!(again.block_entities.get(at), Some(&chest));
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_fall_is_that_of_one_who_was_on_the_stage() {
    let dir = scratch("r644_whose_fall");
    let (mut session, plan) = in_the_end(&dir);
    let on_it = block_feet(plan.middle());
    let off_it = block_feet(plan.middle().add(150, -60, 0));
    let old_island = block_feet(end_arrival());
    for (feet, floor, falls) in [
      (on_it, None, true),
      // He has run over the edge a moment before.
      (off_it, Some(200.0), true),
      // This one has built under the island, and that one is far away.
      (off_it, None, false),
      (old_island, None, false),
    ] {
      begin(&mut session, DragonAct::ByArrows);
      session.tick_story();
      hold_over(&mut session, feet);
      session.skyfall.floor = floor;
      begin(&mut session, DragonAct::Falling);
      session.tick_story();
      assert_eq!(session.is_falling(), falls, "{feet:?} {floor:?}");
      let speed = session.player.body.velocity;
      session.guide_fall();
      let led = session.player.body.velocity != speed;
      assert!(falls || !led, "nothing carries him away");
    }
    // Where the files have him: over the edge he goes on falling from the
    // stage, and in the house that he built there he stands on his own.
    session.level.dragon.act = DragonAct::Angry;
    for (speed, floor) in [(-1.5, true), (0.0, false)] {
      hold_over(&mut session, off_it);
      session.player.body.velocity.y = speed;
      session.open_fall();
      assert_eq!(session.skyfall.floor.is_some(), floor, "at {speed}");
      assert!(!session.is_falling());
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
