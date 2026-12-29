//! The story of the dragon in the session: how it opens and is left, its
//! clocks and what they bring, the ways to the stage and off it, the waking
//! there, and what lies on the stage and in its chests when it goes
//! (docs/dragon_design.md, 4.4, 8, 11 and 14.7; R644). Where the story
//! stands lies in the level (`LevelData::dragon`).
//!
//! THE STONES FOLLOW THE RECORD. Every chunk of the End that comes into the
//! world is brought into agreement with it before anybody sees it
//! (`agree_loaded`, `agree_new`; `stone_agree`). What happens to a chunk
//! that is there already is the work of `stones.rs`.
//!
//! NOTHING OF HIS IS LOST. What lies in a container whose cell goes falls
//! where it was. From the explosion on it comes down round the cloth at the
//! harbour. Until the cloth is there it waits in the session, and before a
//! save and before he leaves the End it falls at his feet instead.
//!
//! The names and figures are our own (APPROX, R644).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_content::{BlockKind, BlockStateId, Content, ItemKind};
use haiku_core::{
  Axis, BlockPos, ChunkPos, DimensionId, DragonAct, EndGate, PosSet,
  StoryNews, StoryTick, Vec3,
};
use haiku_gen::{CellBox, StagePlan};
use haiku_items::{BlockEntity, ItemStack};
use haiku_mobs::{EntityKind, NoSpawnZones};
use haiku_save::LoadedChunk;
use haiku_world::{ChestLoot, ChunkStatus};

use super::travel::end_arrival;
use super::{block_centre, stacks_in, Session};
use crate::arrival::{Arrival, Landing};
use crate::game_error::GameError;
use crate::stone_agree::agree;
use crate::thrown::Thrown;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chat line of a world in which he had been in the End before there was
/// a stage, once, when the End opens (the text is that of the design, 11.5).
const SOMETHING_CAME: &str =
  "Something has come to live in the sky over the harbour.";

/// The chat line of such a world when he first stands on the stage (the text
/// is that of the design, 11.5).
const OLD_WAYS: &str = "The old ways still open, behind you.";

/// The ticks that he can stand on the arrival stone before she comes all the
/// same (section 12 of the design; APPROX, R644).
const STANDS_AT_MOST: u32 = 200;

/// The ticks for which one who has not been on the stage sees the wreck from
/// below: until its last piece is gone (`PIECES` in stones.rs; section 8.3).
const WATCHED_FOR: u32 = 282;

/// The blocks from the middle of the stage, counted level, and the lowest
/// layer, within which her bars, her music and her sky belong to him
/// (section 10; APPROX, R644).
const NEAR: (f64, f64) = (300.0, 128.0);

/// The lowest layer that belongs to the stage (section 4.2; APPROX, R644).
const LOWEST: i32 = 144;

/// The blocks beyond the rock that still count as the stage, for the
/// creatures that may not appear there by themselves (`StagePlan::holds`;
/// APPROX, R644).
const BEYOND: i32 = 20;

/// How far over the ground one is thrown up by the explosion at the most, in
/// blocks, and with what speed (section 8.3; APPROX, R644).
const THROWN_UP: (f64, f64) = (40.0, 3.6);

/// How far under his feet a floor carries one who was saved where the stage
/// had been, in blocks (APPROX, R644).
const STRAGGLERS_FLOOR: f64 = 4.0;

/// How far under his feet a swimmer has a floor when he has landed, in
/// blocks (section 8.4; APPROX, R644).
const SWIMS_OVER: i32 = 3;

/// The blocks from the middle of the cloth at which his things come down
/// round it (section 8.3; APPROX, R644).
const ROUND_THE_CLOTH: f64 = 6.0;

/// The turn from one of them to the next, as a share of a whole one, so that
/// no two lie together (own value, R644).
const NEXT_TURN: f64 = 0.382;

/// The number in the record that says that no place for a gate was free
/// (`TownRecord::gates`).
const NO_PLACE: u8 = 4;

/// The yaw with which he looks north, from the stump over the stage, and
/// south, from the gate over the harbour to the ship.
const NORTH: f32 = 180.0;

/// See `NORTH`.
const SOUTH: f32 = 0.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the story needs from tick to tick (R640, R644). Runtime only.
#[derive(Debug, Default)]
pub(super) struct StoryWatch {
  /// Where a crystal rang in this tick, and that of which tower it was.
  pub(super) rings: Vec<(u8, Vec3)>,
  /// The act that was seen last. A new one brings what `follow_act` does,
  /// whoever has begun it.
  pub(super) act: DragonAct,
  /// The ticks that he has stood on the arrival stone since he came.
  stood: u32,
  /// The towers whose crystal has fallen on him, one bit each.
  pub(super) grazed: u8,
  /// The flight of one whom the wave of a crystal has pushed off its tower,
  /// until he has come down (R702).
  pub(super) thrown: Option<Thrown>,
  /// The ticks since the crystal of each tower blew up, as long as the ring
  /// of its fire is on its way to him (R703).
  pub(super) blasts: [Option<u32>; 4],
  /// Whether the stage was just written into the chunk that comes into the
  /// world, so that its containers are still empty. This and the three that
  /// follow go from `agree_loaded` or `agree_new` to `settle_land`, which
  /// clears them in the same step.
  raised: bool,
  /// Whether the stage was just taken out of that chunk, since it is gone.
  razed: bool,
  /// Whether what lay in it comes to him on the arrival stone, as after
  /// `dragon reset`, and does not fall where it was.
  to_him: bool,
  /// The block entities of the cells of that chunk that have changed.
  lost: Vec<(BlockPos, BlockEntity)>,
  /// The stacks that wait for the cloth, and the points of experience.
  waiting: Vec<ItemStack>,
  /// See `waiting`.
  points: u32,
  /// Whether the chat has told him of the old ways.
  told_ways: bool,
  /// Whether the files had him up there although the stage is gone. It is
  /// looked at once the land under him is there (`catch_a_straggler`).
  straggles: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// What one can pick up of a thing that lies about: its stacks and its
/// points of experience. A boat gives itself and what is in its chest, and
/// an arrow that sticks somewhere is one again. `None` for what flies, burns
/// or falls.
fn goods_of(
  kind: &EntityKind,
  c: &Content,
) -> Option<(Vec<ItemStack>, u32)> {
  match kind {
    EntityKind::Item(item) => Some((vec![item.stack.clone()], 0)),
    EntityKind::ExperienceOrb(orb) => Some((Vec::new(), orb.value)),
    EntityKind::Boat(boat) => {
      let mut stacks = vec![ItemStack::of(boat.item(), 1, c)];
      if let Some(chest) = &boat.chest {
        stacks.extend(chest.clone().take_all());
      }
      Some((stacks, 0))
    }
    EntityKind::Arrow(arrow) if arrow.stuck.is_some() && arrow.pickup => {
      let plain = || ItemStack::of(ItemKind::Arrow, 1, c);
      Some((vec![arrow.tip.clone().unwrap_or_else(plain)], 0))
    }
    _ => None,
  }
}

// How the story opens, is left, and goes on.
impl Session {
  /// Opens the story of a world: last in `create`, and in every change of
  /// dimension once the fleet of the other side is there. Does nothing
  /// outside of the End.
  ///
  /// The first time it asks whether he had been in the End before there was
  /// a stage, and whether he knew the house at the harbour, and the record
  /// keeps the answers. From then on the level has the story in it, so no
  /// older build opens this world (docs/dragon_design.md, 11.5).
  ///
  /// That level goes to the save thread and is not waited for. The thread
  /// has all the land that he has just left before it, and the first way
  /// into the End of each world stood still for that, 0.8 to 1.4 s (R720).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when the files cannot be asked for the old way.
  pub(super) fn open_story(&mut self) -> Result<(), GameError> {
    if self.dimension != DimensionId::End {
      return Ok(());
    }
    if self.level.dragon.old_way.is_none() {
      let platform = end_arrival().chunk();
      let old = self.save.holds_chunk(platform).map_err(GameError::Save)?;
      let knew = self.house_stands();
      self.level.dragon.old_way = Some(old);
      self.level.dragon.knew_house = knew;
      // Before any land of the End is written, whose chunks are higher than
      // an older build knows: after a crash in between, it would open the
      // world and refuse that land. The thread keeps the order in which it
      // is given its work, and `WorldSave::write_world` sees to it when the
      // disk refuses this one.
      self.save.send_level(&self.level);
      if old || knew {
        self.chat.push(SOMETHING_CAME.to_owned());
      }
    }
    self.level.dragon.opened();
    self.story.act = self.level.dragon.act;
    self.story.stood = 0;
    let feet = self.player.body.pos;
    self.story.straggles = self.level.dragon.act == DragonAct::Gone
      && self.generator.stage_plan().holds(feet);
    self.open_fall();
    self.resume_fight();
    Ok(())
  }

  /// Takes one to the cloth who was saved on the stage although it is gone:
  /// the files are written in the order chunks, level, player, and the game
  /// may have ended in between (section 11.2 of the design). It is asked as
  /// soon as the land is there. One who has something under his feet has
  /// built there himself, and stays.
  fn catch_a_straggler(&mut self) {
    if !self.story.straggles || !self.is_full(self.player_chunk()) {
      return;
    }
    self.story.straggles = false;
    let down = Vec3::new(0.0, -STRAGGLERS_FLOOR, 0.0);
    let under = self.player.body.aabb().expand_towards(down);
    let falls = self.world.collisions(under).is_empty();
    if falls && self.is_there() && !self.flies() {
      let cloth = self.generator.harbour_town().cloth();
      self.player.leave_boat(&self.world);
      self.wait_for(Landing::Quay, cloth);
    }
  }

  /// Tells the record that he leaves this dimension, right after the ships
  /// were left (`leave_ships`). The stones follow at once, so that no light
  /// of a tower that is down stays behind in the land beside it.
  pub(super) fn leave_story(&mut self) {
    if self.dimension != DimensionId::End {
      return;
    }
    self.level.dragon.leave();
    self.story.act = self.level.dragon.act;
    self.story.rings.clear();
    self.story.thrown = None;
    self.story.blasts = [None; 4];
    self.player.spared = false;
    self.leave_stones();
    self.leave_fall();
  }

  /// Tick step after that of the ships: the glass, the crystals that are
  /// struck, the clocks of the record, what they bring, and whether he is
  /// spared.
  ///
  /// Behind the loading screen and while an arrival waits no clock runs and
  /// no glass is looked at.
  pub(super) fn tick_story(&mut self) {
    self.story.rings.clear();
    if self.dimension != DimensionId::End {
      return;
    }
    self.player.spared = self.is_spared();
    if self.arrival.is_none() {
      self.catch_a_straggler();
    }
    if self.curtain || self.arrival.is_some() {
      return;
    }
    // The fight strikes her heart after this step, so her end begins here
    // in the tick that follows.
    self.follow_act();
    self.watch_crystals();
    self.run_blasts();
    let now = self.story_now();
    for news in self.level.dragon.tick(now) {
      match news {
        StoryNews::Surges(tower) => self.surge(usize::from(tower)),
        StoryNews::Blast(tower) => self.blast(usize::from(tower)),
        StoryNews::Down(_) => self.begin_save(),
        // `follow_act` sees every act that begins. That a crystal has struck
        // the floor is for the score.
        StoryNews::Begins(_) | StoryNews::Lands(_) => {}
      }
    }
    self.follow_act();
    self.follow_fall();
    self.player.spared = self.is_spared();
    self.hand_down();
  }

  /// What the record cannot know by itself, for this tick.
  fn story_now(&mut self) -> StoryTick {
    let on_stage = self.is_on_stage();
    let on_stone = on_stage && self.is_on_platform();
    self.story.stood = if on_stone { self.story.stood + 1 } else { 0 };
    let waited = self.story.stood >= STANDS_AT_MOST;
    // One who has not been on the stage watches the wreck from below, by the
    // command alone, and it ends when the last piece is gone.
    let shown =
      self.is_falling() || self.level.dragon.clock >= WATCHED_FOR;
    StoryTick {
      on_stage,
      left_platform: on_stage && (!on_stone || waited),
      sees_her: self.sees_her(),
      landed: shown && self.has_landed(),
    }
  }

  /// Whether he is over the 9 by 9 of Obsidian on which he arrives, also
  /// while he jumps there.
  fn is_on_platform(&self) -> bool {
    let plan = self.generator.stage_plan();
    let feet = BlockPos::containing(self.player.body.pos);
    let floor = plan.arrival().y;
    feet.y >= floor && plan.is_platform(BlockPos { y: floor, ..feet })
  }

  /// Whether he has come down from the stage (section 8.4 of the design):
  /// he sits in nothing, and below the stage he stands on a loaded block, or
  /// swims with a floor within `SWIMS_OVER` blocks under him.
  pub(super) fn has_landed(&self) -> bool {
    let body = &self.player.body;
    let feet = BlockPos::containing(body.pos);
    if !self.is_there()
      || self.player.vehicle.is_some()
      || feet.y >= LOWEST
      || !self.is_full(feet.chunk())
    {
      return false;
    }
    if body.in_water {
      let mut under = (1..=SWIMS_OVER).map(|down| feet.add(0, -down, 0));
      return under.any(|at| self.is_floor(at));
    }
    body.on_ground
  }

  /// Whether a block that carries somebody is in the cell `at`.
  fn is_floor(&self, at: BlockPos) -> bool {
    let blocks = &self.world.content().blocks;
    let state = self.world.block(at);
    state.is_some_and(|state| {
      let shape = blocks.info(state).collision;
      !blocks.shape(shape).is_empty()
    })
  }

  /// Whether he flies, with wings or without.
  pub(super) fn flies(&self) -> bool {
    self.player.abilities.flying || self.player.is_gliding()
  }

  /// Lets happen what an act brings that has begun since the last look,
  /// whoever has begun it: a clock, the fight, or a command.
  fn follow_act(&mut self) {
    let act = self.level.dragon.act;
    if self.story.act == act {
      return;
    }
    self.story.act = act;
    match act {
      DragonAct::ByArrows | DragonAct::ByHand => {
        self.player.leave_boat(&self.world);
        self.begin_save();
      }
      DragonAct::Falling => self.begin_fall(),
      DragonAct::Gone => {
        self.player.spared = false;
        self.hand_down();
        self.begin_save();
      }
      DragonAct::Unmet
      | DragonAct::Coming
      | DragonAct::Circling
      | DragonAct::LockBreaks
      | DragonAct::Angry => {}
    }
  }

  /// She has blown up (section 8.3 of the design). Whoever is near over the
  /// stage is thrown up, unless he flies, and all that lies on it is taken
  /// to the cloth. The stones are the work of `tick_stones`, and his fall is
  /// that of `guide_fall`.
  pub(super) fn begin_fall(&mut self) {
    self.player.leave_boat(&self.world);
    self.begin_to_fall();
    self.take_up(None);
    let (most, speed) = THROWN_UP;
    let feet = self.player.body.pos;
    let over = feet.y - f64::from(StagePlan::TOP + 1);
    let plan = self.generator.stage_plan();
    let near = plan.holds(feet) && over < most;
    if near && self.is_there() && !self.flies() {
      let body = &mut self.player.body;
      body.velocity.y = speed;
      body.on_ground = false;
      body.fall_distance = 0.0;
    }
  }

  /// Whether the timer of the autosave stands still: from the deciding hit
  /// to the landing, for one who is there. Who has flown off after the hit
  /// would else go without a save for as long as he stays away.
  pub(super) fn holds_saves(&self) -> bool {
    self.is_her_end()
  }

  /// Whether her end goes on before him: from the deciding hit on, where she
  /// is, and from the explosion on, wherever he is in the End.
  fn is_her_end(&self) -> bool {
    self.level.dragon.is_ending() && self.near_stage()
  }

  /// Whether nothing hurts him (section 8 of the design): while her end goes
  /// on before him, and on the way down for one whose last floor was the
  /// stage, whom the net has still to catch.
  ///
  /// Who has flown off and stands elsewhere is hurt as everybody is. Her end
  /// waits for him as long as he likes, and he would fall through the void
  /// without an end.
  fn is_spared(&self) -> bool {
    let ends = self.level.dragon.is_ending();
    ends && (self.near_stage() || self.comes_from_stage())
  }
}

// The stones of the chunks that come into the world.
impl Session {
  /// Brings a chunk out of the files into agreement with the story before it
  /// comes into the world, and says whether it changed a block, so that the
  /// chunk needs new light. `loaded` reaches over all layers of the End.
  ///
  /// It does nothing for a chunk that is not `Full`, for which `agree_new`
  /// comes later. The block entities of the cells that it changes are taken
  /// out of `loaded` and kept until `settle_land`, or they would hang on a
  /// cell of air for ever. What was scheduled for those cells goes too.
  pub(super) fn agree_loaded(&mut self, loaded: &mut LoadedChunk) -> bool {
    let full = loaded.chunk.status == ChunkStatus::Full;
    if self.dimension != DimensionId::End || !full {
      return false;
    }
    let c = self.world.content();
    let plan = self.generator.stage_plan();
    let record = &mut self.level.dragon;
    let told = agree(&plan, record, &mut loaded.chunk, c);
    let razed = !told.changed.is_empty() && !record.stage_stands();
    self.story.raised = told.raised;
    self.story.razed = razed;
    self.story.to_him = told.anew;
    if told.changed.is_empty() {
      return false;
    }
    if !loaded.block_entities.is_empty() || !loaded.ticks.is_empty() {
      let changed: PosSet<BlockPos> = told.changed.into_iter().collect();
      let (lost, kept) = std::mem::take(&mut loaded.block_entities)
        .into_iter()
        .partition(|(at, _)| changed.contains(at));
      self.story.lost = lost;
      loaded.block_entities = kept;
      loaded.ticks.retain(|tick| !changed.contains(&tick.pos));
    }
    true
  }

  /// Brings the loaded chunk `pos` into agreement with the story right
  /// before it is finished: every chunk that was not `Full` in the files.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  pub(super) fn agree_new(&mut self, pos: ChunkPos) {
    if self.dimension != DimensionId::End {
      return;
    }
    let c = self.world.content();
    let plan = self.generator.stage_plan();
    let record = &mut self.level.dragon;
    let chunk = self
      .world
      .chunk_mut(pos)
      .expect("a chunk that is about to be finished is loaded");
    let told = agree(&plan, record, chunk, c);
    self.story.raised = told.raised;
    let held = self.block_entities.in_chunk(pos).into_iter();
    let held: Vec<BlockPos> = held.map(|(at, _)| at).collect();
    if held.is_empty() {
      return;
    }
    let changed: PosSet<BlockPos> = told.changed.into_iter().collect();
    for at in held.into_iter().filter(|at| changed.contains(at)) {
      self.lose_entry(at);
    }
  }

  /// Fills the containers that were just raised in the chunk `pos`, and
  /// drops what `agree_loaded` kept of it. It comes at the end of `adopt`,
  /// and right after a chunk was finished.
  ///
  /// While the stage stands the stacks fall where they were, and after
  /// `dragon reset` they come to him. Once she has blown up they go to the
  /// cloth, with every thing that lies in the chunk from layer 144 up.
  ///
  /// Is there rock now where he is, since he came to the harbour in the air,
  /// he is taken to the arrival (section 11.5 of the design).
  pub(super) fn settle_land(&mut self, pos: ChunkPos) {
    let c = self.world.content();
    let raised = std::mem::take(&mut self.story.raised);
    let razed = std::mem::take(&mut self.story.razed);
    let to_him = std::mem::take(&mut self.story.to_him);
    for (at, entity) in std::mem::take(&mut self.story.lost) {
      let stacks = stacks_in(entity, c);
      if razed || to_him {
        self.story.waiting.extend(stacks);
      } else {
        self
          .entities
          .drop_stacks(block_centre(at), stacks, &mut self.rng);
      }
    }
    if razed {
      self.take_up(Some(pos));
    }
    if raised {
      self.fill_stage(pos);
      if self.is_in_new_rock(pos) {
        let arrival = self.generator.stage_plan().arrival();
        self.player.leave_boat(&self.world);
        // Before the wait, in which no save begins (`set_down`).
        self.begin_save();
        self.wait_for(Landing::Stage, arrival);
      }
    }
  }

  /// Gives the containers of the stage in the loaded chunk `pos` what they
  /// hold from the first. Only where the container stands without contents,
  /// so none gets its stock twice.
  fn fill_stage(&mut self, pos: ChunkPos) {
    let c = self.world.content();
    let plan = self.generator.stage_plan();
    for (at, stock) in plan.stocks_in(pos) {
      let state = self.world.block(at).unwrap_or(BlockStateId::AIR);
      let kind = c.blocks.kind_of(state);
      let holds = kind.is_chest()
        || matches!(kind, BlockKind::Barrel | BlockKind::Lectern);
      if holds && self.block_entities.get(at).is_none() {
        self.fill_at(at, ChestLoot::Ship(stock));
      }
    }
  }

  /// Whether his body is in a block of the chunk `pos`, which the stage has
  /// just been written into. Not one who is on his way already.
  fn is_in_new_rock(&self, pos: ChunkPos) -> bool {
    if self.arrival.is_some() || !self.is_there() {
      return false;
    }
    let body = self.player.body.aabb();
    let (lo, hi) =
      (BlockPos::containing(body.min), BlockPos::containing(body.max));
    let cells = CellBox::new([lo.x, lo.y, lo.z], [hi.x, hi.y, hi.z]);
    cells
      .cells()
      .filter(|at| at.y >= LOWEST && at.chunk() == pos)
      .any(|at| self.is_floor(at))
  }
}

// What waits for the cloth.
impl Session {
  /// Keeps `stacks` for the cloth at the harbour: what lies in the chests of
  /// an island that goes.
  pub(super) fn send_to_cloth(&mut self, stacks: Vec<ItemStack>) {
    self.story.waiting.extend(stacks);
  }

  /// Takes up all that lies on the stage, or on it in the chunk `only`, for
  /// the cloth at the harbour.
  ///
  /// # Panics
  ///
  /// When a thing is gone that was listed just now.
  pub(super) fn take_up(&mut self, only: Option<ChunkPos>) {
    let c = self.world.content();
    let plan = self.generator.stage_plan();
    for (id, feet) in self.entities.things() {
      let chunk = BlockPos::containing(feet).chunk();
      if only.is_some_and(|pos| pos != chunk) || !plan.holds(feet) {
        continue;
      }
      let thing = self.entities.get(id).expect("it was listed just now");
      if let Some((stacks, points)) = goods_of(&thing.kind, c) {
        self.story.waiting.extend(stacks);
        self.story.points += points;
        self.entities.remove(id);
      }
    }
  }

  /// Whether nothing waits.
  fn waits_for_nothing(&self) -> bool {
    self.story.waiting.is_empty() && self.story.points == 0
  }

  /// Sets down what waits: round the cloth, once its land is `Full`, and at
  /// his feet while the stage stands, which is what `dragon reset` leaves.
  fn hand_down(&mut self) {
    if self.waits_for_nothing() {
      return;
    }
    if self.level.dragon.stage_stands() {
      self.drop_waiting();
      return;
    }
    let cloth = self.generator.harbour_town().cloth();
    if self.dimension != DimensionId::End
      || !self.ring_full(cloth.chunk(), 1)
    {
      return;
    }
    let middle = block_centre(cloth);
    let stacks = std::mem::take(&mut self.story.waiting);
    for (n, stack) in stacks.into_iter().enumerate() {
      let turn = n as f64 * NEXT_TURN * TAU;
      let way = Vec3::new(turn.cos(), 0.0, turn.sin());
      let at = middle + way * ROUND_THE_CLOTH;
      self.entities.drop_stacks(at, vec![stack], &mut self.rng);
    }
    let points = std::mem::take(&mut self.story.points);
    self.entities.drop_xp(middle, points);
  }

  /// Lets everything that still waits for the cloth at the harbour fall at
  /// his feet: first in every save, and before the first chunk leaves the
  /// world in a change of dimension.
  ///
  /// Is the land of the cloth there, it comes down in its own place even
  /// now: he may be in the air over nothing. It goes on waiting while an
  /// arrival does, when nothing is saved and his feet are at a place whose
  /// land is not there yet.
  pub(super) fn drop_waiting(&mut self) {
    if !self.level.dragon.stage_stands() {
      self.hand_down();
    }
    let lands = self.world.chunk(self.player_chunk()).is_some();
    if self.waits_for_nothing() || self.arrival.is_some() || !lands {
      return;
    }
    let at = self.player.saved_feet();
    let stacks = std::mem::take(&mut self.story.waiting);
    self.entities.drop_stacks(at, stacks, &mut self.rng);
    let points = std::mem::take(&mut self.story.points);
    self.entities.drop_xp(at, points);
  }
}

// The ways to the stage and off it.
impl Session {
  /// Where an End Portal of another dimension leads, by the seed and the
  /// record alone, since the End is not open yet: to the stage while she
  /// lives or was never met, and once she is gone to the harbour (section
  /// 4.4 of the design). For one who wakes on the stage it says where that
  /// is (`respawn_centres`).
  ///
  /// Was no place free for the gate of the harbour, it leads to the platform
  /// of old where he had been before, and else to the cloth (9.1).
  pub(super) fn end_landing(&self) -> (Landing, BlockPos) {
    let record = &self.level.dragon;
    if record.stage_stands() {
      return (Landing::Stage, self.generator.stage_plan().arrival());
    }
    let no_gate = record.town.gates[0] == NO_PLACE;
    if no_gate && record.old_way == Some(true) {
      return (Landing::EndPlatform, end_arrival());
    }
    (Landing::Quay, self.harbour_landing())
  }

  /// The cell at the harbour in which one arrives: before its gate, as the
  /// record has its place, or on the cloth when it has none.
  fn harbour_landing(&self) -> BlockPos {
    let town = self.generator.harbour_town();
    match self.level.dragon.town.gates[0] {
      NO_PLACE => town.cloth(),
      // Nobody has looked for its place yet. The first one it will be, or a
      // place not far from it.
      place => town.arrival(usize::from(place.saturating_sub(1))).0,
    }
  }

  /// Ends a trip to the stage or to the harbour, whose land is there: sets
  /// him down, turns him, and begins a save. `landing` is `Landing::Stage`
  /// or `Landing::Quay`. Until then he waits at the focus of the trip, so
  /// the cell in which he shall stand is the one that he is in.
  pub(super) fn land_on_stage(&mut self, landing: Landing) {
    let cell = BlockPos::containing(self.player.body.pos);
    self.stand_at(cell);
    let on_stage = landing == Landing::Stage;
    self.face(if on_stage { NORTH } else { SOUTH });
    self.story.stood = 0;
    let record = &self.level.dragon;
    let old = record.old_way == Some(true) || record.knew_house;
    let first = record.act == DragonAct::Unmet && !self.story.told_ways;
    if on_stage && old && first {
      self.story.told_ways = true;
      self.chat.push(OLD_WAYS.to_owned());
    }
    self.begin_save();
  }

  /// Whether every End Portal of the End is shut: from the deciding hit to
  /// the landing.
  ///
  /// Who has flown away from her after the hit finds them open. She waits
  /// for him (`DragonRecord::leave`), and without wings he would not come
  /// back to the stage, nor out of the End.
  pub(super) fn gates_shut(&self) -> bool {
    self.is_her_end()
  }

  /// Which gate of the stage or of the harbour the portal cell `cell`
  /// belongs to, or `None` for every other End Portal of the End.
  pub(super) fn gate_at(&self, cell: BlockPos) -> Option<EndGate> {
    if self.dimension != DimensionId::End {
      return None;
    }
    let record = &self.level.dragon;
    if record.stage_stands() {
      let plan = self.generator.stage_plan();
      let gates = [EndGate::Home, EndGate::Old, EndGate::Harbour];
      let found =
        gates.into_iter().find(|gate| plan.gate(*gate).contains(&cell));
      if found.is_some() {
        return found;
      }
    }
    let c = self.world.content();
    let town = self.generator.harbour_town();
    [EndGate::Home, EndGate::Old]
      .into_iter()
      .zip(record.town.gates)
      .filter(|(_, place)| (1..NO_PLACE).contains(place))
      .find(|(gate, place)| {
        let cells = town.gate(*gate, usize::from(*place) - 1, c);
        cells.iter().any(|(at, _)| *at == cell)
      })
      .map(|(gate, _)| gate)
  }

  /// Takes him through `gate` to another place of the End (section 4.4 of
  /// the design; R640). The End stays open, so nothing is unloaded here: his
  /// land follows him as on every way.
  ///
  /// # Errors
  ///
  /// As `leave_for`.
  pub(super) fn take_gate(
    &mut self,
    gate: EndGate,
  ) -> Result<(), GameError> {
    let (landing, target) = match gate {
      EndGate::Home => return self.leave_end(),
      EndGate::Old => (Landing::EndPlatform, end_arrival()),
      EndGate::Harbour => (Landing::Quay, self.harbour_landing()),
    };
    self.set_out_within(landing, target)
  }

  /// Sets out for the cell `target`, another place of the End.
  ///
  /// The save comes before the trip, as in every other one, since nothing is
  /// written while an `Arrival` waits (R572). So a stack that he has put
  /// into a chest right before is there once, whatever he does in the wait.
  /// He is held until it is written, and stays when the disk refuses it
  /// (`depart`; R720).
  ///
  /// # Errors
  ///
  /// As `leave_for`.
  pub(super) fn set_out_within(
    &mut self,
    landing: Landing,
    target: BlockPos,
  ) -> Result<(), GameError> {
    self.close_menu();
    self.player.sign_edit = None;
    self.reading = None;
    self.player.leave_boat(&self.world);
    self.entities.forget_pearls();
    self.hush();
    self.save_retry_in = 0;
    self.begin_save();
    let arrival = Arrival {
      target,
      axis: Axis::X,
      candidates: Vec::new(),
      landing,
    };
    self.leave_for(self.dimension, arrival)
  }

  /// Lets him wait for the land round `target`, a cell of the End, in which
  /// a trip with this `landing` ends.
  ///
  /// It counts as one more change of dimension, so the renderer begins anew
  /// behind the loading screen. The watch of the strongholds hands the
  /// entity store empty zones after each of them
  /// (`StrongholdWatch::refresh`), so what the ships handed over last is
  /// forgotten, and `guard_ships` does it again. So is his last floor: he
  /// does not fall from it when he comes out somewhere else.
  pub(super) fn wait_for(&mut self, landing: Landing, target: BlockPos) {
    self.arrival = Some(Arrival {
      target,
      axis: Axis::X,
      candidates: Vec::new(),
      landing,
    });
    self.travels += 1;
    // The block under the crosshair was one of the other place.
    self.target = None;
    self.fleet.zones = NoSpawnZones::none();
    self.fleet.no_spawn = NoSpawnZones::none();
    self.forget_floor();
    self.wait_at_focus();
    self.portal_timer.arrived();
  }
}

// Who is on the stage, and who wakes there.
impl Session {
  /// Whether he is on the stage while it stands: alive, no spectator, and
  /// within its bounds from layer 144 up.
  pub(super) fn is_on_stage(&self) -> bool {
    self.dimension == DimensionId::End
      && self.level.dragon.stage_stands()
      && self.is_there()
      && self.generator.stage_plan().holds(self.player.body.pos)
  }

  /// Whether he is near enough to the stage for its bars, its music and its
  /// mood (section 10 of the design): within 300 blocks of its middle and
  /// from layer 128 up, or anywhere in the End while he falls.
  pub(super) fn near_stage(&self) -> bool {
    if self.dimension != DimensionId::End {
      return false;
    }
    if self.level.dragon.act == DragonAct::Falling {
      return true;
    }
    let (across, low) = NEAR;
    let place = self.place();
    let middle = self.generator.stage_plan().middle().center();
    let away = (place - middle).horizontal_length();
    away <= across && place.y >= low
  }

  /// The box of the stage while it stands, as low and high corner: no
  /// hostile creature appears in it by itself (section 4.5 of the design).
  /// `guard_ships` alone asks for it.
  pub(super) fn story_no_spawn(&self) -> Option<([i32; 3], [i32; 3])> {
    let stands = self.dimension == DimensionId::End
      && self.level.dragon.stage_stands();
    stands.then(|| {
      let BlockPos { x, z, .. } = self.generator.stage_plan().middle();
      let reach = StagePlan::REACH + BEYOND;
      let top = self.world.dimension.heights.max_y();
      ([x - reach, LOWEST, z - reach], [x + reach, top, z + reach])
    })
  }

  /// Whether the dead player wakes on the stage: he died there while she
  /// lives (section 11.3 of the design). `wake_dimension` asks it. A dead
  /// body lies still, so its place is that of his death, after a load too.
  pub(super) fn wakes_on_stage(&self) -> bool {
    self.player.dead
      && self.dimension == DimensionId::End
      && self.level.dragon.stage_stands()
      && self.generator.stage_plan().holds(self.player.body.pos)
  }

  /// Wakes him on the arrival stone, once the land round it is `Full`. It
  /// takes the place of `Player::respawn` in `finish_respawn`. His respawn
  /// point stays as it is.
  pub(super) fn wake_on_stage(&mut self) {
    self.player.revive(&self.world);
    self.stand_at(self.generator.stage_plan().arrival());
    self.face(NORTH);
    let body = &mut self.player.body;
    body.pitch = 0.0;
    body.prev_pitch = 0.0;
    // As a respawn does: the game owns the look, and takes this one (R572).
    self.facing = Some((NORTH, Some(0.0)));
    self.story.stood = 0;
    self.resume_fight();
  }

  /// Where a crystal rang in this tick, and that of which tower it was, 0 to
  /// 3: for its picture and for the score.
  pub(super) fn crystal_rings(&self) -> &[(u8, Vec3)] {
    &self.story.rings
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    CookingStation, DamageSource, DamageType, DyeColor, MobKind, RockKind,
  };
  use haiku_core::{
    ChunkRect, DragonRecord, EntityId, StonePatch, Tower, TowerStage,
  };
  use haiku_items::Furnace;
  use haiku_mobs::SpawnReason;
  use haiku_player::RespawnPoint;

  use super::super::menu_tests::dropped;
  use super::super::stage_fixture::{
    at_the_glass, chest_with, go_and_come, in_the_end, kind, kinds, load,
    put, read, rim, saved,
  };
  use super::super::stronghold_fixture::{open, reopen, scratch, stand};
  use super::super::travel::block_feet;
  use super::*;
  use crate::chunk_budget::ChunkBudget;
  use crate::portal_timer::PortalTimer;

  /// What he has put into a chest of the stage.
  const GEM: ItemKind = ItemKind::Diamond;

  /// A cell on the bare ground of the island, in the chunk whose corner is
  /// the middle.
  fn on_the_ground(plan: &StagePlan) -> BlockPos {
    plan.middle().add(5, 0, 5)
  }

  /// The nine chunks round the one that holds `at`.
  fn round(at: BlockPos) -> impl Iterator<Item = ChunkPos> {
    ChunkRect::around(at.chunk(), 1).positions()
  }

  /// Sets the act of the story as if it had been so for a while.
  fn act(session: &mut Session, act: DragonAct) {
    session.level.dragon.act = act;
    session.story.act = act;
  }

  #[test]
  fn r644_it_is_asked_once_whether_he_had_been_there_before() {
    let dir = scratch("r644_old_way");
    let mut session = open(&dir);
    let asked = |session: &Session| {
      let record = &session.level.dragon;
      (record.old_way, record.knew_house)
    };
    assert_eq!(asked(&session), (None, false), "nobody asks elsewhere");
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    assert_eq!(asked(&session), (Some(false), false), "a new world");
    let said = |session: &Session| {
      session.chat.iter().any(|line| line == SOMETHING_CAME)
    };
    assert!(!said(&session));
    // An older build has saved the platform, and left him in the End.
    let platform = saved(end_arrival().chunk(), &[], Vec::new()).chunk;
    session.world.insert_chunk(platform);
    session.level.dragon = DragonRecord::default();
    session.close().expect("the world is saved");
    let mut session = reopen(&dir);
    assert_eq!(asked(&session), (Some(true), false));
    assert!(said(&session), "{:?}", session.chat);
    // It is asked no second time, and nothing more is said.
    session.chat.clear();
    session.level.dragon.old_way = Some(false);
    session.open_story().expect("the files can be read");
    assert_eq!(asked(&session), (Some(false), false));
    assert!(!said(&session));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_an_end_portal_leads_where_the_story_stands() {
    let dir = scratch("r644_landing");
    let mut session = open(&dir);
    let stage = session.generator.stage_plan().arrival();
    let town = session.generator.harbour_town();
    for (act, gate, old_way, landing, target) in [
      (DragonAct::Unmet, 0, None, Landing::Stage, stage),
      (DragonAct::Angry, 0, Some(true), Landing::Stage, stage),
      (DragonAct::ByHand, 1, None, Landing::Stage, stage),
      (DragonAct::Falling, 0, None, Landing::Quay, town.arrival(0).0),
      (DragonAct::Gone, 1, None, Landing::Quay, town.arrival(0).0),
      (DragonAct::Gone, 3, Some(true), Landing::Quay, town.arrival(2).0),
      (DragonAct::Gone, 4, Some(false), Landing::Quay, town.cloth()),
      (
        DragonAct::Gone,
        4,
        Some(true),
        Landing::EndPlatform,
        end_arrival(),
      ),
    ] {
      let record = &mut session.level.dragon;
      record.act = act;
      record.old_way = old_way;
      record.town.gates[0] = gate;
      let way = session.end_landing();
      assert_eq!(way, (landing, target), "{act:?} {gate} {old_way:?}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_she_comes_as_he_steps_off_the_stone_or_after_200_ticks() {
    let dir = scratch("r644_stone");
    let (mut session, plan) = in_the_end(&dir);
    let stone = block_feet(plan.arrival());
    let now = |session: &Session| session.level.dragon.act;
    stand(&mut session, stone);
    for _ in 0..100 {
      session.tick_story();
    }
    // A jump is no step.
    stand(&mut session, stone + Vec3::new(0.0, 1.25, 0.0));
    for _ in 0..99 {
      session.tick_story();
    }
    assert_eq!(now(&session), DragonAct::Unmet);
    // Nor does time go by behind the loading screen, or for the dead.
    session.curtain = true;
    session.tick_story();
    session.curtain = false;
    session.player.dead = true;
    session.tick_story();
    session.player.dead = false;
    assert_eq!(now(&session), DragonAct::Unmet);
    for _ in 0..200 {
      session.tick_story();
    }
    assert_eq!(now(&session), DragonAct::Coming);
    session.leave_story();
    assert_eq!(now(&session), DragonAct::Unmet, "she comes anew");
    session.story.stood = 0;
    stand(&mut session, stone + Vec3::new(5.0, 0.0, 0.0));
    session.tick_story();
    assert_eq!(now(&session), DragonAct::Coming);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_what_lies_in_his_chest_on_the_island_comes_down_at_the_cloth() {
    let dir = scratch("r644_cloth");
    let (mut session, plan) = in_the_end(&dir);
    let at = on_the_ground(&plan);
    load(&mut session, [at.chunk()]);
    stand(&mut session, block_feet(plan.arrival()));
    put(&mut session, at, BlockKind::Chest);
    let chest = chest_with(ItemKind::Diamond);
    session.block_entities.insert(at, chest);
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    let beside = block_feet(at.add(1, 0, 1));
    session.entities.throw_item(stick, beside, Vec3::ZERO, None);
    session.entities.drop_xp(beside, 7);
    act(&mut session, DragonAct::Falling);
    // The island goes while the chunk is in the files.
    go_and_come(&mut session, at.chunk());
    assert_eq!(kind(&session, at), BlockKind::Air);
    assert!(session.block_entities.positions().is_empty(), "on thin air");
    let waiting = kinds(&session.story.waiting);
    assert_eq!(waiting, [ItemKind::Diamond, ItemKind::Stick]);
    assert_eq!(session.story.points, 7);
    assert!(session.entities.is_empty());
    // The land of the cloth is not there yet, and he hangs over nothing.
    session.hand_down();
    session.drop_waiting();
    assert_eq!(session.story.waiting.len(), 2);
    let cloth = session.generator.harbour_town().cloth();
    load(&mut session, round(cloth));
    session.hand_down();
    assert!(session.waits_for_nothing());
    let mut lie = kinds(&dropped(&session));
    lie.sort_by_key(|kind| format!("{kind:?}"));
    assert_eq!(lie, [ItemKind::Diamond, ItemKind::Stick]);
    for (_, feet) in session.entities.things() {
      let away = (feet - block_centre(cloth)).horizontal_length();
      assert!(away < 8.0, "{away} blocks from the cloth");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_what_waits_falls_at_his_feet_before_a_save() {
    let dir = scratch("r644_feet");
    let (mut session, plan) = in_the_end(&dir);
    act(&mut session, DragonAct::Falling);
    let feet = plan.middle().add(3, 20, 3);
    stand(&mut session, block_feet(feet));
    load(&mut session, [feet.chunk()]);
    let sticks = ItemStack::of(ItemKind::Stick, 3, Content::get());
    session.send_to_cloth(vec![sticks]);
    // Nothing is saved while a trip waits, so it goes on waiting too.
    session.wait_for(Landing::Quay, feet);
    session.begin_save();
    assert_eq!(session.story.waiting.len(), 1);
    session.arrival = None;
    session.begin_save();
    assert!(session.waits_for_nothing());
    let things = session.entities.things();
    assert_eq!(things.len(), 1);
    assert_eq!(BlockPos::containing(things[0].1), feet);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_his_furnace_in_the_air_outlives_the_stage() {
    // It stood there before the stage did, so the chunk is mixed.
    let dir = scratch("r644_furnace");
    let (mut session, plan) = in_the_end(&dir);
    let at = plan.middle().add(9, 20, 9);
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::Furnace);
    let furnace = Furnace::new(CookingStation::Furnace);
    let entity = BlockEntity::Furnace(Box::new(furnace));
    let held = vec![(at, entity.clone())];
    let loaded = saved(at.chunk(), &[(at, state)], held);
    session.adopt(loaded).expect("the chunk is taken in");
    assert_ne!(kind(&session, at.add(0, -21, 0)), BlockKind::Air, "rock");
    let still = |session: &Session| {
      assert_eq!(kind(session, at), BlockKind::Furnace);
      assert_eq!(session.block_entities.get(at), Some(&entity));
    };
    still(&session);
    for now in [DragonAct::Angry, DragonAct::Falling, DragonAct::Gone] {
      act(&mut session, now);
      go_and_come(&mut session, at.chunk());
      still(&session);
    }
    assert_eq!(kind(&session, at.add(0, -21, 0)), BlockKind::Air);
    assert!(session.waits_for_nothing());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_container_of_the_stage_is_filled_once_and_spills_as_it_goes() {
    let dir = scratch("r644_stock");
    let (mut session, site) = at_the_glass(&dir, 3);
    let plan = session.generator.stage_plan();
    let holds_things = |at: &BlockPos| {
      matches!(session.block_entities.get(*at), Some(BlockEntity::Chest(_)))
    };
    let at = site
      .chunks()
      .into_iter()
      .flat_map(|pos| plan.stocks_in(pos))
      .map(|(at, _)| at)
      .find(holds_things)
      .expect("the Stack has something in store, from the first");
    let stood = kind(&session, at);
    let contents = |session: &Session| match session.block_entities.get(at) {
      Some(BlockEntity::Chest(chest)) => chest.clone(),
      other => panic!("no container at {at:?}, but {other:?}"),
    };
    let full = |session: &Session| {
      let chest = contents(session);
      (0..chest.len()).any(|slot| chest.slot(slot).is_some())
    };
    assert!(full(&session), "it has its stock from the first");
    session.block_entities.remove(at);
    let mine = chest_with(GEM);
    session.block_entities.insert(at, mine.clone());
    go_and_come(&mut session, at.chunk());
    assert_eq!(session.block_entities.get(at), Some(&mine), "once");
    // The tower falls while he is away. His diamond lies in the rubble.
    session.level.dragon.towers[3] = Tower::DOWN;
    go_and_come(&mut session, at.chunk());
    assert_ne!(kind(&session, at), stood);
    assert_eq!(session.block_entities.get(at), None);
    let lie = kinds(&dropped(&session));
    assert_eq!(lie.iter().filter(|kind| **kind == GEM).count(), 1);
    let mut things = session.entities.things().into_iter();
    assert!(things.any(|(_, feet)| BlockPos::containing(feet) == at));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_who_dies_on_the_stage_wakes_on_the_stump_while_she_lives() {
    let dir = scratch("r644_wakes");
    let (mut session, plan) = in_the_end(&dir);
    let arrival = plan.arrival();
    load(&mut session, round(arrival));
    let bed = RespawnPoint::bed(BlockPos::new(200, 70, 4), 0.0);
    session.player.respawn = Some(bed);
    let died = block_feet(on_the_ground(&plan));
    for now in DragonAct::ALL {
      act(&mut session, now);
      stand(&mut session, died);
      session.player.health = 0.0;
      session.player.dead = true;
      let stands = now < DragonAct::Falling;
      assert_eq!(session.wakes_on_stage(), stands, "{now:?}");
      let wakes = session.wake_dimension();
      if !stands {
        assert_eq!(wakes, DimensionId::Overworld, "{now:?}: in his bed");
        continue;
      }
      assert_eq!(wakes, DimensionId::End);
      session.respawn();
      assert!(!session.player.dead, "{now:?}");
      assert_eq!(session.player.health, session.player.max_health());
      assert_eq!(session.player.body.pos, block_feet(arrival), "{now:?}");
      assert_eq!(session.take_facing(), Some((180.0, Some(0.0))), "north");
      assert_eq!(session.player.respawn, Some(bed), "it stays his bed");
      assert_eq!(session.level.dragon.act, now, "nothing is set back");
    }
    // At the harbour under it the rule of today holds.
    act(&mut session, DragonAct::Angry);
    let harbour = session.generator.harbour_plan().bedside();
    stand(&mut session, block_feet(harbour));
    session.player.dead = true;
    assert!(!session.wakes_on_stage());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_gates_lead_where_they_say_and_are_shut_at_her_end() {
    let dir = scratch("r644_gates");
    let (mut session, plan) = in_the_end(&dir);
    session.level.dragon.old_way = Some(true);
    session.level.dragon.knew_house = true;
    let gates = [EndGate::Old, EndGate::Harbour, EndGate::Home];
    let cells: Vec<ChunkPos> = gates
      .into_iter()
      .flat_map(|gate| plan.gate(gate))
      .map(BlockPos::chunk)
      .collect();
    load(&mut session, cells);
    assert_eq!(session.gate_at(plan.middle()), None);
    let town = session.generator.harbour_town();
    for gate in gates {
      let cell = plan.gate(gate)[4];
      assert_eq!(kind(&session, cell), BlockKind::EndPortal, "{gate:?}");
      assert_eq!(session.gate_at(cell), Some(gate));
      stand(&mut session, block_feet(cell));
      let ends =
        [DragonAct::ByArrows, DragonAct::ByHand, DragonAct::Falling];
      for now in ends {
        act(&mut session, now);
        assert!(session.gates_shut() && session.holds_saves());
        for _ in 0..5 {
          session.tick_portal().expect("nothing is saved");
        }
        assert!(!session.arriving(), "{gate:?} in {now:?}");
      }
      act(&mut session, DragonAct::Circling);
      assert!(!session.gates_shut() && !session.holds_saves());
      session.portal_timer = PortalTimer::default();
      session.tick_portal().expect("the trip starts");
      let trip = session.arrival.take().expect("the land is waited for");
      let (landing, target) = match gate {
        EndGate::Old => (Landing::EndPlatform, end_arrival()),
        EndGate::Harbour => (Landing::Quay, town.arrival(0).0),
        EndGate::Home => (Landing::Spawn, session.world.spawn),
      };
      assert_eq!((trip.landing, trip.target), (landing, target));
      let leaves = gate == EndGate::Home;
      assert_eq!(session.dimension() != DimensionId::End, leaves);
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_who_flies_away_from_her_end_can_leave_and_it_waits_for_him() {
    let dir = scratch("r644_flies_away");
    let (mut session, plan) = in_the_end(&dir);
    act(&mut session, DragonAct::ByHand);
    stand(&mut session, block_feet(on_the_ground(&plan)));
    session.tick_story();
    assert!(session.player.spared && session.gates_shut());
    let full = session.player.health;
    let source = DamageSource::new(DamageType::OutOfWorld);
    session
      .player
      .hurt(&source, 9.0, &mut session.world, &mut session.rng);
    assert_eq!(session.player.health, full, "nothing hurts him");
    // At his old island the gates are open, and the world is saved. There
    // the void hurts him again, or he would fall through it for ever.
    stand(&mut session, block_feet(end_arrival()));
    assert!(!session.gates_shut() && !session.holds_saves());
    session.tick_story();
    assert!(!session.player.spared);
    session
      .player
      .hurt(&source, 9.0, &mut session.world, &mut session.rng);
    assert!(session.player.health < full);
    session.leave_story();
    let record = &session.level.dragon;
    assert_eq!((record.act, record.clock), (DragonAct::ByHand, 44));
    assert!(!session.player.spared);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_explosion_throws_him_up_and_takes_what_lies_there() {
    let dir = scratch("r644_wreck");
    let (mut session, plan) = in_the_end(&dir);
    let ground = block_feet(on_the_ground(&plan));
    let high = ground + Vec3::new(0.0, 45.0, 0.0);
    let away = block_feet(end_arrival());
    for (feet, flies, up) in [
      (ground, false, true),
      (ground, true, false),
      (high, false, false),
      (away, false, false),
    ] {
      act(&mut session, DragonAct::ByArrows);
      stand(&mut session, feet);
      session.player.abilities.flying = flies;
      session.player.vehicle = Some(EntityId(99));
      let stack = ItemStack::of(ItemKind::Stick, 1, Content::get());
      let lies = session.entities.throw_item(
        stack,
        ground,
        Vec3::ZERO,
        None,
      );
      session.level.dragon.act = DragonAct::Falling;
      session.tick_story();
      assert_eq!(session.player.vehicle, None);
      let speed = session.player.body.velocity.y;
      assert_eq!(speed > 3.0, up, "{feet:?} {flies}: {speed}");
      assert!(session.entities.get(lies).is_none(), "it is taken up");
      assert_eq!(session.story.waiting.len(), 1);
      session.story.waiting.clear();
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_fall_ends_on_a_floor_and_in_no_boat_and_no_waterfall() {
    let dir = scratch("r644_lands");
    let (mut session, _) = in_the_end(&dir);
    act(&mut session, DragonAct::Falling);
    session.open_fall();
    let cloth = session.generator.harbour_town().cloth();
    let feet = block_feet(cloth);
    stand(&mut session, feet);
    session.player.body.on_ground = true;
    assert!(!session.has_landed(), "land that is not loaded is no land");
    load(&mut session, round(cloth));
    assert!(session.has_landed());
    session.player.vehicle = Some(EntityId(99));
    assert!(!session.has_landed(), "in a boat");
    session.player.vehicle = None;
    session.player.dead = true;
    assert!(!session.has_landed(), "dead");
    session.player.dead = false;
    // His own waterfall in the air, and the sea with a floor.
    session.player.body.in_water = true;
    assert!(!session.has_landed(), "nothing is under him");
    let stone = BlockKind::Rock(RockKind::EndStone);
    put(&mut session, cloth.add(0, -3, 0), stone);
    assert!(session.has_landed());
    session.player.body.in_water = false;
    stand(&mut session, feet + Vec3::new(0.0, 100.0, 0.0));
    assert!(!session.has_landed(), "on the island");
    stand(&mut session, feet);
    session.player.spared = true;
    session.tick_story();
    assert_eq!(session.level.dragon.act, DragonAct::Gone);
    assert!(!session.player.spared, "from now on it hurts again");
    assert!(session.is_saving(), "and the world is saved");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_one_who_was_saved_where_the_stage_had_been_stands_on_the_cloth() {
    for (tag, floor) in [("r644_falls", false), ("r644_built", true)] {
      let dir = scratch(tag);
      let (mut session, plan) = in_the_end(&dir);
      let feet = on_the_ground(&plan);
      stand(&mut session, block_feet(feet));
      session.level.dragon.act = DragonAct::Gone;
      session.open_story().expect("the files can be read");
      session.tick_story();
      assert!(!session.arriving(), "his land is not there yet");
      load(&mut session, [feet.chunk()]);
      if floor {
        put(&mut session, feet.add(0, -1, 0), BlockKind::Dirt);
      }
      session.tick_story();
      assert_eq!(session.arriving(), !floor, "{tag}");
      if let Some(trip) = &session.arrival {
        let cloth = session.generator.harbour_town().cloth();
        assert_eq!((trip.landing, trip.target), (Landing::Quay, cloth));
      }
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r644_one_in_the_air_where_rock_comes_is_taken_to_the_arrival() {
    let dir = scratch("r644_in_rock");
    let (mut session, plan) = in_the_end(&dir);
    let under = plan.middle().add(5, -4, 5);
    stand(&mut session, block_feet(under));
    let own = under.chunk();
    load(&mut session, [ChunkPos::new(own.x + 1, own.z)]);
    assert!(!session.arriving(), "that is not his chunk");
    load(&mut session, [own]);
    let trip = session.arrival.clone().expect("he cannot stay there");
    let arrival = plan.arrival();
    assert_eq!((trip.landing, trip.target), (Landing::Stage, arrival));
    assert_eq!(session.player.body.pos, block_feet(arrival));
    assert!(session.is_saving(), "what he did until now is not lost");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_stack_in_a_chest_before_a_gate_is_there_once() {
    let dir = scratch("r644_one_stack");
    let (mut session, plan) = in_the_end(&dir);
    let at = on_the_ground(&plan);
    let feet = block_feet(at.add(1, 0, 0));
    load(&mut session, [at.chunk()]);
    stand(&mut session, feet);
    session.save_all().expect("saved with the diamond in no chest");
    put(&mut session, at, BlockKind::Chest);
    let chest = chest_with(ItemKind::Diamond);
    session.block_entities.insert(at, chest.clone());
    session.take_gate(EndGate::Old).expect("the disk takes it");
    // Whatever changes in the wait is as if it had not been.
    session.block_entities.remove(at);
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::End);
    assert_eq!(again.player.body.pos, feet, "he stands before the gate");
    assert!(!again.arriving());
    read(&mut again, at.chunk());
    assert_eq!(again.block_entities.get(at), Some(&chest));
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r720_a_gate_of_the_end_waits_for_the_disk_or_keeps_him() {
    let dir = scratch("r720_gate");
    let (mut session, plan) = in_the_end(&dir);
    let feet = block_feet(on_the_ground(&plan));
    stand(&mut session, feet);
    session.finish_saving().expect("the disk writes until now");
    let in_the_way = session.save.dir().join("level.dat.tmp");
    std::fs::create_dir(&in_the_way).expect("the folder is made");
    let travels = session.travels();
    session.take_gate(EndGate::Old).expect("the game goes on");
    assert!(!session.arriving() && !session.is_away());
    assert_eq!(session.travels(), travels);
    assert_eq!(session.player.body.pos, feet, "he stays before it");
    std::fs::remove_dir(&in_the_way).expect("the folder goes");
    // In play he waits for the save, and goes when it is written.
    session.chunk_budget = Some(std::time::Duration::from_millis(6));
    session.take_gate(EndGate::Old).expect("it waits");
    assert!(!session.arriving() && session.trip_holds_him());
    session.finish_saving().expect("there is room again");
    session.tick_departure().expect("it begins");
    assert!(session.arriving() && !session.is_leaving());
    assert_eq!(session.travels(), travels + 1);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r720_a_gate_that_shuts_in_the_wait_lets_go_of_him() {
    let dir = scratch("r720_gate_shuts");
    let (mut session, plan) = in_the_end(&dir);
    let at = on_the_ground(&plan);
    let feet = block_feet(at);
    load(&mut session, [at.chunk()]);
    stand(&mut session, feet);
    put(&mut session, at, BlockKind::EndPortal);
    session.chunk_budget = Some(std::time::Duration::from_millis(6));
    session.take_gate(EndGate::Old).expect("it waits");
    assert!(session.trip_holds_him() && session.player.sheltered);
    // An arrow that he had shot before strikes her heart now.
    act(&mut session, DragonAct::ByArrows);
    session.finish_saving().expect("saves");
    session.tick_departure().expect("nothing begins");
    assert!(!session.is_away() && !session.player.sheltered);
    assert_eq!(session.player.body.pos, feet, "he sees her end");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_no_monster_appears_on_the_stage_by_itself_while_it_stands() {
    let dir = scratch("r644_no_spawn");
    let (mut session, plan) = in_the_end(&dir);
    let ground = on_the_ground(&plan);
    session.guard_ships();
    let refuses = |session: &Session, at: BlockPos| {
      session.entities.no_spawn_zones().refuses(at)
    };
    let glass = plan.tower(0).glass().lo;
    let glass = BlockPos::new(glass[0], glass[1] + 1, glass[2]);
    for at in [ground, glass, plan.arrival()] {
      assert!(refuses(&session, at), "{at:?}");
    }
    let low = ground.add(0, 143 - ground.y, 0);
    assert!(!refuses(&session, low), "under it they may");
    act(&mut session, DragonAct::Gone);
    session.guard_ships();
    assert!(!refuses(&session, ground));
    // In the other dimensions there is no stage.
    act(&mut session, DragonAct::Unmet);
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens");
    assert_eq!(session.story_no_spawn(), None);
    assert!(!session.is_on_stage() && !session.near_stage());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_who_quits_and_comes_back_finds_the_story_where_it_was() {
    let dir = scratch("r644_quits");
    let (mut session, plan) = in_the_end(&dir);
    let feet = block_feet(on_the_ground(&plan));
    let crystal = |clock: u32| Tower {
      stage: TowerStage::Broken,
      clock,
      struck: 0,
    };
    // One that ticks goes on, one that was falling lies on the floor, and
    // one of an older build, which had 76 ticks left, has them still (R703).
    let left = [crystal(400), crystal(200), crystal(10), Tower::default()];
    let found = [crystal(224), crystal(200), crystal(76), Tower::default()];
    for (now, clock, then) in [
      (DragonAct::Coming, 100, 100),
      (DragonAct::Circling, 0, 0),
      (DragonAct::LockBreaks, 30, 30),
      (DragonAct::Angry, 0, 0),
      (DragonAct::ByArrows, 90, 0),
      (DragonAct::ByHand, 200, 44),
      (DragonAct::Falling, 300, 300),
      (DragonAct::Gone, 0, 0),
    ] {
      act(&mut session, now);
      session.level.dragon.clock = clock;
      session.level.dragon.hearts = 4;
      session.level.dragon.towers = left;
      stand(&mut session, feet);
      session.close().expect("the world is saved");
      session = reopen(&dir);
      let record = &session.level.dragon;
      assert_eq!((record.act, record.clock), (now, then), "{now:?}");
      assert_eq!((record.hearts, record.towers), (4, found), "{now:?}");
      assert_eq!(session.player.body.pos, feet, "{now:?}");
      assert_eq!(session.story.act, now, "nothing begins by it");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_new_land_is_raised_in_any_order_and_no_glass_breaks_by_it() {
    for back in [false, true] {
      let dir = scratch(&format!("r644_new_land_{back}"));
      let (mut session, plan) = in_the_end(&dir);
      let site = plan.tower(3);
      act(&mut session, DragonAct::Circling);
      stand(&mut session, rim(&site));
      let [lo, .., hi] = site.chunks();
      let land = ChunkRect { lo, hi }.grown(1);
      let mut order: Vec<ChunkPos> = land.positions().collect();
      if back {
        order.reverse();
      }
      // Each comes from the generator, decorated and bare.
      let arrives = |session: &mut Session, pos: ChunkPos| {
        let mut chunk = saved(pos, &[], Vec::new()).chunk;
        chunk.status = ChunkStatus::Decorated;
        session.world.insert_chunk(chunk);
        session.finish_ready(pos, &mut ChunkBudget::unlimited());
        session.tick_story();
      };
      for pos in order {
        arrives(&mut session, pos);
      }
      let stands = |session: &Session| {
        let raised = |pos: ChunkPos| {
          let patch = session.level.dragon.patch(pos);
          session.is_full(pos) && patch.has(StonePatch::RAISED)
        };
        let glass = BlockKind::StainedGlass(DyeColor::Magenta);
        assert!(site.chunks().into_iter().all(raised));
        assert!(site.glass().cells().all(|at| kind(session, at) == glass));
        assert_eq!(session.level.dragon.glasses_broken(), 0);
      };
      stands(&session);
      // One of them was damaged on the disk, and is made anew.
      let hurt = site.chunks()[1];
      let gone = session.world.remove_chunk(hurt);
      assert!(gone.is_some(), "it was loaded");
      session.tick_story();
      assert_eq!(session.level.dragon.glasses_broken(), 0);
      arrives(&mut session, hurt);
      stands(&session);
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r644_a_tower_whose_glass_broke_is_down_when_he_comes_back() {
    let dir = scratch("r644_comes_back");
    let (mut session, _) = at_the_glass(&dir, 3);
    assert!(session.level.dragon.break_glass(3));
    session.tick_story();
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens");
    let tower = session.level.dragon.towers[3];
    assert_eq!(tower.stage, TowerStage::Down);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let plan = session.generator.stage_plan();
    for pos in plan.tower(3).chunks() {
      read(&mut session, pos);
      let chunk = session.world.chunk(pos).expect("it is loaded");
      assert!(chunk.is_bare_in(15..=19), "its top is gone: {pos:?}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_quit_at_every_7th_tick_of_her_end_has_it_begin_again() {
    let dir = scratch("r644_quits_at_her_end");
    let (mut session, plan) = in_the_end(&dir);
    let feet = block_feet(on_the_ground(&plan));
    stand(&mut session, feet);
    for (now, ticks, from) in [
      (DragonAct::ByArrows, DragonRecord::BY_ARROWS, 0),
      (
        DragonAct::ByHand,
        DragonRecord::BY_HAND,
        DragonRecord::TO_HIM,
      ),
    ] {
      for clock in (0..ticks).step_by(7) {
        act(&mut session, now);
        session.level.dragon.clock = clock;
        session.close().expect("the world is saved");
        session = reopen(&dir);
        let record = &session.level.dragon;
        assert_eq!((record.act, record.clock), (now, from), "at {clock}");
        assert_eq!(session.player.body.pos, feet, "at {clock}");
        session.tick_story();
        assert!(session.player.spared, "nothing hurts him");
        assert!(session.gates_shut() && session.holds_saves());
      }
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_who_leaves_the_end_and_returns_finds_what_the_table_says() {
    let dir = scratch("r644_leaves");
    let (mut session, _) = in_the_end(&dir);
    let tower = |stage: TowerStage, clock: u32, struck: u8| Tower {
      stage,
      clock,
      struck,
    };
    // A crystal ticks and she tears at a ruin. Both lie still when he comes
    // back, and the last tower is whole.
    let left = [
      tower(TowerStage::Broken, 200, 0),
      tower(TowerStage::Torn, 12, 5),
      Tower::DOWN,
      Tower::default(),
    ];
    let found = [Tower::DOWN, Tower::DOWN, Tower::DOWN, Tower::default()];
    for (now, clock, then, later) in [
      (DragonAct::Unmet, 0, DragonAct::Unmet, 0),
      (DragonAct::Coming, 100, DragonAct::Unmet, 0),
      (DragonAct::Circling, 0, DragonAct::Circling, 0),
      (DragonAct::LockBreaks, 30, DragonAct::LockBreaks, 0),
      (DragonAct::Angry, 0, DragonAct::Angry, 0),
      (DragonAct::ByArrows, 90, DragonAct::ByArrows, 0),
      (DragonAct::ByHand, 200, DragonAct::ByHand, 44),
      (DragonAct::Falling, 300, DragonAct::Gone, 0),
      (DragonAct::Gone, 0, DragonAct::Gone, 0),
    ] {
      act(&mut session, now);
      let record = &mut session.level.dragon;
      record.clock = clock;
      record.hearts = 3;
      record.towers = left;
      for to in [DimensionId::Overworld, DimensionId::End] {
        session.switch_dimension(to).expect("it opens");
        let record = &session.level.dragon;
        let stands = (record.act, record.clock);
        assert_eq!(stands, (then, later), "{now:?}, in {to:?}");
        assert_eq!((record.hearts, record.towers), (3, found), "{now:?}");
        assert!(!session.player.spared, "{now:?}, in {to:?}");
      }
      assert_eq!(session.story.act, then, "nothing begins by it");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_creature_that_he_brings_to_the_stage_stays() {
    let dir = scratch("r644_brings");
    let (mut session, plan) = in_the_end(&dir);
    let ground = on_the_ground(&plan);
    load(&mut session, [ground.chunk()]);
    stand(&mut session, block_feet(ground.add(3, 0, 3)));
    // Two zombies by command: one up here, one in the air of the harbour.
    let [up, low] = [ground.y, 100].map(|y| {
      let feet = block_feet(BlockPos { y, ..ground });
      let why = SpawnReason::Command;
      let (world, rng) = (&session.world, &mut session.rng);
      session
        .entities
        .summon(MobKind::Zombie, feet, why, world, rng)
        .expect("there is room for it")
    });
    session.guard_ships();
    assert!(session.entities.get(up).is_some(), "nobody sends it away");
    assert!(session.entities.get(low).is_none(), "there it is quiet");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
