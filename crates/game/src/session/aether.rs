//! The dream in the session: the wards of its island, the horn that answers
//! the bell on its pier, the wind over it, the flowers beside its path, what
//! comes back out of the clouds, and how far one sees there
//! (docs/aether_design.md, 3.4, 5, 6 and 9.5; R616).
//!
//! The house of the dream has a fire, food and a bath as that at the harbour
//! has, so these are in `harbour.rs`. The way into the dream and out of it
//! is in `dreaming.rs`. Every figure and every line of the chat here is our
//! own (APPROX, R616).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_content::{BlockKind, BlockStateId};
use haiku_core::{
  BlockPos, ChunkPos, DimensionId, DragonAct, EntityId, Vec3,
};
use haiku_gen::AetherPlan;
use haiku_items::ItemStack;
use haiku_mobs::EntityKind;
use haiku_world::{ChestLoot, ChunkStatus, SetBlockFlags};

use super::travel::block_feet;
use super::Session;
use crate::arrival::Landing;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most chunks that are drawn, and the most that live, round one who
/// dreams (APPROX, R616). There is no land beyond the islets, and the chunks
/// out there would still be made, lit and saved.
const DREAM_REACH: u32 = 12;

/// The least chunks that are drawn round one who is on the stage of the
/// dragon (APPROX, R640): the far towers stand 209 blocks from its arrival,
/// and with fewer they are lost in the fog.
const STAGE_REACH: u32 = 16;

/// The ticks from the moment his eyes open to the horn (APPROX, R616).
const HORN_AFTER_WAKING: u32 = 60;

/// The ticks from the bell to the horn that answers it (APPROX, R616).
const HORN_AFTER_BELL: u32 = 50;

/// The ticks in which no second horn answers the bell (APPROX, R616).
const BELL_RESTS: u32 = 300;

/// How far from the ear the horn is heard, in blocks (APPROX, R616).
const HORN_REACH: f64 = 12.0;

/// How far in the south she is who blows it, in blocks (APPROX, R616). It
/// gives the side alone, since `HORN_REACH` gives the loudness.
const FAR_OUT: f64 = 1_000.0;

/// The ticks of the first dream after which one who has opened no book is
/// told of the one by the window (APPROX, R616).
const HINT_AFTER: u32 = 600;

/// The line that tells him (APPROX, R616).
const THE_BOOK_KNOWS: &str =
  "There is a book by the window. It knows the way out.";

/// The line for what came back from the clouds (APPROX, R616).
const ON_THE_DOORSTEP: &str = "Something lies on the doorstep.";

/// The ticks in which that line comes once at the most (APPROX, R616).
const TOLD_RESTS: u32 = 100;

/// The cell beside the porch where a boat is found that went over the edge
/// (APPROX, R616).
const BERTH: BlockPos = BlockPos::new(3, 213, 9);

/// The wind over the lawn, and that under its layer, on the stairs and on
/// the pier, as shares of the loudest one (APPROX, R616).
const LAWN_WIND: f32 = 0.08;

/// See `LAWN_WIND`.
const PIER_WIND: f32 = 0.16;

/// The wind at the end of a fall (APPROX, R616).
const FALL_WIND: f32 = 0.6;

/// The reply to `dream rebuild` outside the dream (APPROX, R616).
const NOT_THE_DREAM: &str = "There is nothing to rebuild outside the dream";

/// The reply to `dream rebuild` when no chunk of the island is loaded
/// (APPROX, R616).
const NOT_LOADED: &str = "No part of the island is loaded";

/// The message of a thing that is gone although nothing took it.
const LISTED: &str = "the thing was listed just now";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the session remembers of the dream from tick to tick (R616). Runtime
/// only, and new in each dream. Each count is in ticks, and 0 is for none.
#[derive(Debug, Default)]
pub(super) struct AetherWatch {
  /// Until the horn is heard far out.
  horn: u32,
  /// Until the hint at the book by the window.
  hint: u32,
  /// Until a horn answers the bell again.
  bell: u32,
  /// Until the chat tells of the doorstep again.
  told: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Takes one tick off `left` and says whether that was the last of them.
fn runs_out(left: &mut u32) -> bool {
  let ran = *left > 0;
  *left = left.saturating_sub(1);
  ran && *left == 0
}

impl Session {
  /// Guards the house, the pool, the way down, the pier and the walk in the
  /// north, and begins the watch of a new dream. Does nothing outside the
  /// dream.
  ///
  /// It has to come before any land of the dream is asked for: the pool runs
  /// over its rim, and stands still because it is warded.
  pub(super) fn guard_aether(&mut self) {
    if !self.world.dimension.dream {
      return;
    }
    self.aether = AetherWatch::default();
    let corner = |[x, y, z]: [i32; 3]| BlockPos::new(x, y, z);
    let wards = AetherPlan.wards().map(|w| (corner(w.lo), corner(w.hi)));
    self.world.set_wards(wards.to_vec());
  }

  /// Tick step of the dream, before the player moves: its fire, the horn and
  /// the hint, then the fall of the player, and after it whatever else has
  /// sunk into the clouds.
  pub(super) fn tick_aether(&mut self) {
    if !self.world.dimension.dream {
      return;
    }
    self.tend_fire();
    // Behind the loading screen he hears nothing and reads nothing.
    if !self.curtain {
      self.count_down();
    }
    self.catch_faller();
    self.fetch_lost();
  }

  /// Lets one tick of the watch go by. One who has a book open needs no hint
  /// at it any more.
  fn count_down(&mut self) {
    if self.reading.is_some() {
      self.aether.hint = 0;
    }
    self.aether.bell = self.aether.bell.saturating_sub(1);
    self.aether.told = self.aether.told.saturating_sub(1);
    if runs_out(&mut self.aether.hint) {
      self.chat.push(THE_BOOK_KNOWS.to_owned());
    }
    if runs_out(&mut self.aether.horn) {
      let south = self.player.body.pos + Vec3::new(0.0, 0.0, FAR_OUT);
      self.play_sound(Sound::Horn, VoicePlace::Toward(south, HORN_REACH));
    }
  }

  /// His eyes open in the dream: the horn is heard in a while, and in the
  /// `first` dream he is told of the book when he has opened none by then.
  pub(super) fn dream_begins(&mut self, first: bool) {
    self.aether.horn = HORN_AFTER_WAKING;
    self.aether.hint = if first { HINT_AFTER } else { 0 };
  }

  /// A bell was rung. In the dream a horn answers it from far out, though
  /// not again before `BELL_RESTS` ticks are over. The ship comes to a ring
  /// that finds the horn at rest as well (R617).
  pub(super) fn bell_in_aether(&mut self) {
    if !self.world.dimension.dream {
      return;
    }
    self.call_far_ship();
    if self.aether.bell > 0 {
      return;
    }
    self.aether.bell = BELL_RESTS;
    self.aether.horn = HORN_AFTER_BELL;
  }

  /// How loud the wind of the dream is where the player is, 0 in its house
  /// and outside the dream. In a fall it rises from the height at which the
  /// clouds close over him to that at which he falls out of them.
  pub(super) fn aether_wind(&self) -> f32 {
    if !self.world.dimension.dream || self.player.dead {
      return 0.0;
    }
    let body = &self.player.body;
    let feet = body.pos;
    if AetherPlan.house().contains(BlockPos::containing(feet)) {
      return 0.0;
    }
    if feet.y >= f64::from(AetherPlan::LAWN) {
      return LAWN_WIND;
    }
    // The body of a rider counts as standing, whatever his boat does.
    let stands = body.on_ground && self.player.vehicle.is_none();
    if stands || self.player.abilities.flying {
      return PIER_WIND;
    }
    let (from, to) = (AetherPlan::FADES_UNDER, AetherPlan::FALLS_UNDER);
    let deep = ((from - feet.y) / (from - to)).clamp(0.0, 1.0) as f32;
    PIER_WIND + (FALL_WIND - PIER_WIND) * deep
  }

  /// Sets the flower of the dream `nth`, counted from 1, beside the path,
  /// where the ground is grass and the cell is empty. There are places for
  /// as many dreams as `AetherPlan::flowers` has, and a later one sets none.
  ///
  /// The land beside the path has to be loaded, or none is set.
  pub(super) fn plant_dream_flower(&mut self, nth: u32) {
    let flowers = AetherPlan.flowers();
    let place = nth.checked_sub(1).and_then(|i| flowers.get(i as usize));
    let Some(&(at, kind)) = place else {
      return;
    };
    let blocks = &self.world.content().blocks;
    let ground = self.world.block(at.add(0, -1, 0));
    let grass =
      ground.is_some_and(|s| blocks.kind_of(s) == BlockKind::GrassBlock);
    let bare = self.world.block(at) == Some(BlockStateId::AIR);
    if !grass || !bare {
      return;
    }
    let flower = blocks.default_state(BlockKind::Flower(kind));
    self
      .world
      .set_block(at, flower, SetBlockFlags::LIGHT)
      .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
  }

  /// Brings every item, every boat and every falling block back to the house
  /// that has sunk under the clouds, and tells of it. Whatever else falls,
  /// an arrow, an orb or a creature, is gone.
  fn fetch_lost(&mut self) {
    let lost: Vec<EntityId> = self
      .entities
      .things()
      .into_iter()
      .filter(|(_, feet)| feet.y < AetherPlan::FALLS_UNDER)
      .map(|(id, _)| id)
      .collect();
    let mut found = false;
    for id in lost {
      found |= self.bring_home(id);
    }
    if found && self.aether.told == 0 {
      self.aether.told = TOLD_RESTS;
      self.chat.push(ON_THE_DOORSTEP.to_owned());
    }
  }

  /// Lays the thing `id` down at the house, and says whether it lies there:
  /// an item on the doorstep, a boat with all that is in its chest beside
  /// the porch, and a falling block on the doorstep as its item.
  ///
  /// One that sinks so far out that the house is not loaded waits in the
  /// clouds, since an unloaded chunk would not keep it.
  ///
  /// The player has had his turn before (`catch_faller`). When he sits in
  /// the boat all the same, he is taken out of it here and falls on.
  ///
  /// # Panics
  ///
  /// When `id` is not live. The caller has it from `EntityStore::things`.
  fn bring_home(&mut self, id: EntityId) -> bool {
    let thing = self.entities.get(id).expect(LISTED);
    let from = thing.body.pos;
    let (cell, falling) = match &thing.kind {
      EntityKind::Item(_) => (AetherPlan.doorstep(), None),
      EntityKind::Boat(_) => (BERTH, None),
      EntityKind::FallingBlock(block) => {
        (AetherPlan.doorstep(), Some(block.state))
      }
      _ => return false,
    };
    if !self.is_loaded(cell.chunk()) {
      let above = Vec3::new(from.x, AetherPlan::FALLS_UNDER, from.z);
      self.lay_down(id, above);
      return false;
    }
    let place = block_feet(cell);
    if let Some(state) = falling {
      let c = self.world.content();
      self.entities.remove(id);
      let Some(item) = c.items.block_item(c.blocks.block_of(state)) else {
        return false;
      };
      let stack = ItemStack::new(item, 1, c);
      self.entities.throw_item(stack, place, Vec3::ZERO, None);
      return true;
    }
    if self.player.vehicle == Some(id) {
      self.player.leave_boat(&self.world);
    }
    self.lay_down(id, place);
    true
  }

  /// Sets the thing `id` down with its feet at `feet`, at rest. `cross`
  /// marks the chunks of both places for the next save, and lets a creature
  /// out of a boat.
  ///
  /// # Panics
  ///
  /// When `id` is not live.
  fn lay_down(&mut self, id: EntityId, feet: Vec3) {
    let body = &self.entities.get(id).expect(LISTED).body;
    let (now, prev) = (feet - body.pos, feet - body.prev_pos);
    self.entities.cross(id, now, prev);
    let body = &mut self.entities.get_mut(id).expect(LISTED).body;
    // The sums may be a hair off, and what is a hair inside a floor falls
    // through it.
    body.pos = feet;
    body.prev_pos = feet;
    body.velocity = Vec3::ZERO;
    body.fall_distance = 0.0;
  }

  /// `dream rebuild`: writes the plan of the island into those of its chunks
  /// that are loaded and decorated, and fills the containers that have no
  /// contents, as `ship rebuild` does for a ship.
  ///
  /// It is how a changed island comes to a world whose chunks are saved. A
  /// container with contents keeps them, also when it was emptied. What a
  /// player has built or dug in a cell of the plan is lost, on the lawn too,
  /// and the flowers of the dreams stay. The blocks are written without the
  /// work of their neighbours, or the trunks of chorus would fall.
  ///
  /// # Errors
  ///
  /// `Failed` outside the dream, and when no such chunk is loaded.
  ///
  /// # Panics
  ///
  /// When a loaded cell refuses its block, which the heights of the island
  /// rule out.
  pub(super) fn rebuild_aether(
    &mut self,
  ) -> Result<CommandOutput, CommandError> {
    if !self.world.dimension.dream {
      return Err(CommandError::Failed(NOT_THE_DREAM.to_owned()));
    }
    // R584: the chunks that a terrain worker has are written too.
    self.recall_land();
    let all: Vec<ChunkPos> = AetherPlan.chunks().positions().collect();
    // A chunk that is not decorated yet gets its contents when it is.
    let ready: Vec<ChunkPos> = all
      .iter()
      .copied()
      .filter(|&pos| {
        let chunk = self.world.chunk(pos);
        chunk.is_some_and(|c| c.status != ChunkStatus::Terrain)
      })
      .collect();
    if ready.is_empty() {
      return Err(CommandError::Failed(NOT_LOADED.to_owned()));
    }
    let c = self.world.content();
    let mut changed = 0;
    let mut stocks = Vec::new();
    for &chunk in &ready {
      for (at, state, stock) in AetherPlan.cells_in(chunk, c) {
        let old = self
          .world
          .set_block(at, state, SetBlockFlags::LIGHT)
          .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
        changed += u32::from(old != state);
        stocks.extend(stock.map(|stock| (at, stock)));
      }
      self.mark_changed(chunk);
    }
    // What stood in a changed cell loses its contents now and not in the
    // next tick, or they would pass for those of the chest of the plan.
    let ticking = self.ticking_chunks();
    for event in self.world.drain_events() {
      self.route_world_event(event, &ticking);
    }
    let mut filled = 0;
    for (at, stock) in stocks {
      if self.block_entities.get(at).is_none() {
        self.fill_at(at, ChestLoot::Ship(stock));
        filled += 1;
      }
    }
    Ok(CommandOutput::line(format!(
      "Wrote {changed} cells of the island anew and filled {filled} \
containers, in {} of its {} chunks",
      ready.len(),
      all.len()
    )))
  }

  /// Sets the player on the doorstep of the house, on his feet and at rest.
  /// A boat that he sits in stays where it is.
  pub(super) fn set_on_doorstep(&mut self) {
    self.player.leave_boat(&self.world);
    self.place_player(block_feet(AetherPlan.doorstep()));
    // The block under the crosshair was one of the other place.
    self.target = None;
  }

  /// The distance in chunks up to which land is drawn: the setting, in the
  /// dream `DREAM_REACH` at the most, and at least `STAGE_REACH` on the
  /// stage of the dragon, on the way to it and in the fall from it
  /// (docs/dragon_design.md, 4.5; R640).
  ///
  /// The loading screen waits until every column within the renderer's own
  /// distance is there. So the renderer has to ask here too and not the
  /// settings, or it would wait for land that is never made.
  pub fn drawn_distance(&self) -> u32 {
    let drawn = self.held_near(self.render_distance);
    if self.sees_the_stage() {
      drawn.max(STAGE_REACH)
    } else {
      drawn
    }
  }

  /// Whether the towers of the stage are before him or will be in a moment:
  /// he is on the stage, waits for its land, or falls from it (R640), also
  /// while the net under its edge is still to catch him (R644).
  fn sees_the_stage(&self) -> bool {
    let comes = self
      .arrival
      .as_ref()
      .is_some_and(|arrival| arrival.landing == Landing::Stage);
    let falls = self.dimension == DimensionId::End
      && self.level.dragon.act == DragonAct::Falling;
    comes || falls || self.is_on_stage() || self.is_over_the_net()
  }

  /// `chunks`, and in the dream `DREAM_REACH` at the most.
  pub(super) fn held_near(&self, chunks: u32) -> u32 {
    if self.world.dimension.dream {
      chunks.min(DREAM_REACH)
    } else {
      chunks
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::{Content, ItemKind, RockKind, SmallFlower, WoodType};
  use haiku_core::{Axis, DimensionId};
  use haiku_items::{BlockEntity, BookId, Container};
  use haiku_player::PlayerInput;
  use haiku_world::{ShipStock, WorldEvent};

  use super::super::stronghold_fixture::{
    open, reopen, run, run_until, scratch, stand,
  };
  use super::*;
  use crate::arrival::Arrival;
  use crate::command::Command;
  use crate::fixed_stock::fixed_stock;

  /// Runs the command line in `session`.
  fn command(
    session: &mut Session,
    line: &str,
  ) -> Result<CommandOutput, CommandError> {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
  }

  /// A session in the dream on a new world under `dir`, right after the tick
  /// in which the player has landed in the bed of the house, where he lies
  /// for 30 ticks yet. The command took him there.
  fn dreaming(dir: &Path) -> Session {
    let mut session = open(dir);
    command(&mut session, "dream").expect("he falls asleep");
    run_until(&mut session, "the dream", None, |s| {
      s.dimension() == DimensionId::Aether && !s.arriving()
    });
    session
  }

  /// The kind of the block at `at`, whose chunk is loaded.
  fn kind(session: &Session, at: BlockPos) -> BlockKind {
    let state = session.world.block(at).expect("the chunk is loaded");
    Content::get().blocks.kind_of(state)
  }

  /// Writes a block of `kind` at `at`, with the work of its neighbours. No
  /// ward asks a command.
  fn put(session: &mut Session, at: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    session
      .world
      .set_block(at, state, SetBlockFlags::DEFAULT)
      .expect("the chunk is loaded");
  }

  /// A place over the open clouds, east of the lawn, at the height `y`.
  fn over_the_clouds(y: f64) -> Vec3 {
    Vec3::new(30.5, y, 0.5)
  }

  /// A boat with a chest at `feet`, three diamonds in its fifth slot, and
  /// that chest.
  fn laden_boat(session: &mut Session, feet: Vec3) -> (EntityId, Container) {
    let boat = session.entities.set_chest_boat(WoodType::Cherry, feet, 0.0);
    let diamonds = ItemStack::of(ItemKind::Diamond, 3, Content::get());
    let mut chest = Container::new(27);
    *chest.slot_mut(4) = Some(diamonds);
    assert!(session.entities.set_boat_chest(boat, chest.clone()));
    (boat, chest)
  }

  /// Checks that the boat `boat` lies beside the porch with `chest` in it.
  fn assert_berthed(session: &Session, boat: EntityId, chest: &Container) {
    let hull = session.entities.get(boat).expect("it is not lost");
    let off = (hull.body.pos - block_feet(BERTH)).length();
    assert!(off < 0.01, "the boat is at {:?}", hull.body.pos);
    assert_eq!(session.entities.boat_chest(boat), Some(chest));
  }

  #[test]
  fn r616_he_hears_the_fire_and_a_horn_and_is_told_of_the_book() {
    let dir = scratch("r616_sounds");
    let mut session = dreaming(&dir);
    // The fire was heard in the tick of his landing, at whose end his eyes
    // began to open. From then on:
    let mut heard = Vec::new();
    let mut told = Vec::new();
    for tick in 1..=620 {
      let before = session.sound_count;
      let lines = session.tick(&PlayerInput::default()).expect("ticks");
      if session.sound_count > before {
        heard.push(tick);
      }
      if lines.iter().any(|line| line == THE_BOOK_KNOWS) {
        told.push(tick);
      }
    }
    assert_eq!(heard, [60, 80, 160, 240, 320, 400, 480, 560]);
    assert_eq!(told, [600]);
    // One who has a book open is not told of it, nor is one who knows the
    // dream.
    session.dream_begins(true);
    session.reading = Some((BookId::TheAether, None));
    session.tick_aether();
    assert_eq!(session.aether.hint, 0);
    session.reading = None;
    session.dream_begins(false);
    assert_eq!(session.aether.hint, 0);
    // Behind the loading screen nothing sounds and no time goes by.
    session.curtain = true;
    session.dream_begins(true);
    let before = session.sound_count;
    for _ in 0..700 {
      session.tick_aether();
    }
    assert_eq!(session.sound_count, before);
    assert_eq!((session.aether.horn, session.aether.hint), (60, 600));
    // The fire is the first that he hears after it.
    session.curtain = false;
    session.tick_aether();
    assert_eq!(session.sound_count, before + 1);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_a_horn_answers_the_bell_once_in_300_ticks() {
    let dir = scratch("r616_bell");
    let mut session = dreaming(&dir);
    run(&mut session, 100);
    // On the path, where he hears no fire.
    stand(&mut session, block_feet(BlockPos::new(0, 213, 15)));
    let pos = AetherPlan.bell();
    let mut heard = Vec::new();
    for tick in 0..420 {
      let before = session.sound_count;
      if [0, 60, 299, 310].contains(&tick) {
        session.route_world_event(WorldEvent::BellRung { pos }, &[]);
      }
      session.tick_aether();
      if session.sound_count > before {
        heard.push(tick);
      }
    }
    // Each ring, and the horn 50 ticks after the first and the last.
    assert_eq!(heard, [0, 49, 60, 299, 310, 359]);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    // In the land nobody answers.
    let dir = scratch("r616_bell_awake");
    let mut session = open(&dir);
    session.bell_in_aether();
    assert_eq!((session.aether.horn, session.aether.bell), (0, 0));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_the_wind_is_still_in_the_house_and_rises_in_a_fall() {
    let dir = scratch("r616_wind");
    let mut session = dreaming(&dir);
    let mut wind = |feet: Vec3, on_ground: bool| {
      stand(&mut session, feet);
      session.player.body.on_ground = on_ground;
      session.aether_wind()
    };
    assert_eq!(wind(block_feet(AetherPlan.bedside()), true), 0.0);
    assert_eq!(wind(Vec3::new(0.5, 212.9375, 15.5), true), LAWN_WIND);
    assert_eq!(wind(Vec3::new(0.5, 204.0, 50.5), true), PIER_WIND);
    let fall = |y: f64| (over_the_clouds(y), false);
    let (feet, on_ground) = fall(204.0);
    assert_eq!(wind(feet, on_ground), PIER_WIND);
    let (feet, on_ground) = fall(198.5);
    let half = wind(feet, on_ground);
    assert!((half - 0.38).abs() < 1e-5, "{half}");
    let (feet, on_ground) = fall(193.0);
    let end = wind(feet, on_ground);
    assert!((end - FALL_WIND).abs() < 1e-5, "{end}");
    // One who flies does not fall, and one who is awake hears none of it.
    session.player.abilities.flying = true;
    assert_eq!(session.aether_wind(), PIER_WIND);
    session.player.abilities.flying = false;
    session.world.dimension = DimensionId::Overworld.dimension_type();
    assert_eq!(session.aether_wind(), 0.0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_a_flower_is_set_on_free_grass_for_the_first_32_dreams() {
    let dir = scratch("r616_flowers");
    let mut session = dreaming(&dir);
    let flowers = AetherPlan.flowers();
    session.plant_dream_flower(10);
    let torch = BlockKind::Flower(SmallFlower::Torchflower);
    assert_eq!(kind(&session, flowers[9].0), torch);
    // What he has dug and what he has built there stays.
    let (dug, built) = (flowers[1].0, flowers[2].0);
    put(&mut session, dug.add(0, -1, 0), BlockKind::Dirt);
    let cobble = BlockKind::Rock(RockKind::Cobblestone);
    put(&mut session, built, cobble);
    session.plant_dream_flower(2);
    session.plant_dream_flower(3);
    assert_eq!(kind(&session, dug), BlockKind::Air);
    assert_eq!(kind(&session, built), cobble);
    // There is no dream 0, and the later ones find no place.
    for nth in [0, 33, u32::MAX] {
      session.plant_dream_flower(nth);
    }
    for (at, _) in &flowers[10..] {
      assert_eq!(kind(&session, *at), BlockKind::Air, "{at:?}");
    }
    session.plant_dream_flower(32);
    let (last, flower) = flowers[31];
    assert_eq!(kind(&session, last), BlockKind::Flower(flower));
    // They stand on their grass.
    run(&mut session, 40);
    assert_eq!(kind(&session, flowers[9].0), torch);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_what_falls_into_the_clouds_lies_at_the_house_again() {
    let c = Content::get();
    let dir = scratch("r616_lost");
    let mut session = dreaming(&dir);
    let sand = BlockKind::Sand;
    let emerald = ItemStack::of(ItemKind::Emerald, 2, c);
    session.entities.throw_item(
      emerald.clone(),
      over_the_clouds(196.0),
      Vec3::ZERO,
      None,
    );
    let (boat, chest) = laden_boat(&mut session, over_the_clouds(199.0));
    put(&mut session, BlockPos::new(28, 200, 4), sand);
    let mut told = 0;
    for _ in 0..100 {
      let lines = session.tick(&PlayerInput::default()).expect("ticks");
      told += lines.iter().filter(|line| *line == ON_THE_DOORSTEP).count();
    }
    assert_eq!(told, 1, "three things came, and one line");
    assert_berthed(&session, boat, &chest);
    let doorstep = block_feet(AetherPlan.doorstep());
    let mut found = Vec::new();
    for (id, feet) in session.entities.things() {
      let thing = session.entities.get(id).expect("it was listed");
      match &thing.kind {
        EntityKind::Item(item) => {
          assert!((feet - doorstep).length() < 0.01, "it is at {feet:?}");
          found.push(item.stack.clone());
        }
        EntityKind::FallingBlock(_) => panic!("the sand falls on"),
        _ => {}
      }
    }
    assert_eq!(found.len(), 2);
    let grains = ItemStack::of(ItemKind::Block(sand), 1, c);
    assert!(found.contains(&emerald) && found.contains(&grains));
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_one_who_rides_over_the_edge_is_caught_and_so_is_his_boat() {
    let dir = scratch("r616_rider");
    let mut session = dreaming(&dir);
    let health = session.player.max_health();
    session.player.health = health;
    let assert_on_the_doorstep = |session: &Session| {
      let feet = session.player.body.pos;
      let off = (feet - block_feet(AetherPlan.doorstep())).length();
      assert!(off < 0.01, "he stands at {feet:?}");
      assert_eq!(session.player.vehicle, None);
      assert_eq!(session.player.health, health, "nothing hurts there");
    };
    // A teleport under the clouds is a fall too. He lay in the bed, and has
    // risen after 10 ticks (`Player::wake_in`).
    command(&mut session, "tp 30 150 0").expect("he is over the clouds");
    run(&mut session, 15);
    assert_on_the_doorstep(&session);
    let (boat, chest) = laden_boat(&mut session, over_the_clouds(196.0));
    assert!(session.use_boat(boat, false), "he boards");
    run(&mut session, 60);
    assert_on_the_doorstep(&session);
    assert_eq!(session.dimension(), DimensionId::Aether);
    assert_berthed(&session, boat, &chest);
    // Were he in it still, he would not be carried to the porch with it.
    assert!(session.use_boat(boat, false), "he boards again");
    assert!(session.bring_home(boat));
    assert_eq!(session.player.vehicle, None);
    assert_berthed(&session, boat, &chest);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_a_lost_thing_waits_in_the_clouds_until_the_house_is_loaded() {
    let dir = scratch("r616_waits");
    let mut session = dreaming(&dir);
    let porch = AetherPlan.doorstep().chunk();
    let gone = session.capture_unload(porch);
    session.chat.clear();
    let diamond = ItemStack::of(ItemKind::Diamond, 1, Content::get());
    let id = session.entities.throw_item(
      diamond,
      over_the_clouds(190.0),
      Vec3::ZERO,
      None,
    );
    let feet = |session: &Session| {
      session.entities.get(id).expect("it is not lost").body.pos
    };
    session.fetch_lost();
    assert_eq!(feet(&session), over_the_clouds(193.0));
    assert!(session.chat.is_empty(), "nothing has come yet");
    session.world.insert_chunk(gone.chunk);
    let item = session.entities.get_mut(id).expect("it is not lost");
    item.body.pos.y = 192.5;
    session.fetch_lost();
    assert_eq!(feet(&session), block_feet(AetherPlan.doorstep()));
    assert_eq!(session.chat, [ON_THE_DOORSTEP]);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// The states of the pool and of what runs over its rim.
  fn pool(session: &Session) -> Vec<BlockStateId> {
    let area = AetherPlan.wards()[1];
    let state =
      |at: BlockPos| session.world.block(at).expect("the pool is loaded");
    area.cells().map(state).collect()
  }

  #[test]
  fn r616_the_pool_is_still_after_200_ticks_also_after_a_load() {
    let dir = scratch("r616_pool_still");
    let mut session = dreaming(&dir);
    let before = pool(&session);
    run(&mut session, 200);
    assert!(pool(&session) == before, "the pool has run out");
    let lawn = BlockPos::new(18, AetherPlan::LAWN, 0);
    for ward in AetherPlan.wards() {
      let [x, y, z] = ward.lo;
      assert!(session.world.is_warded(BlockPos::new(x, y, z)));
    }
    assert!(!session.world.is_warded(lawn), "the lawn is free");
    session.close().expect("closes");
    // The wards stand again before the first tick, which asks for land.
    let mut session = reopen(&dir);
    assert_eq!(session.dimension(), DimensionId::Aether);
    assert!(session.world.is_warded(AetherPlan.bed()));
    run_until(&mut session, "the pool", None, |s| {
      [ChunkPos::new(-1, -1), ChunkPos::new(-1, 0)]
        .into_iter()
        .all(|pos| s.is_full(pos))
    });
    run(&mut session, 200);
    assert!(pool(&session) == before, "the pool has run out");
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_no_creature_and_no_portal_does_anything_in_the_dream() {
    let dir = scratch("r616_calm");
    let mut session = dreaming(&dir);
    let travels = session.travels();
    let bedside = AetherPlan.bedside();
    for kind in [BlockKind::NetherPortal, BlockKind::EndPortal] {
      let state = Content::get().blocks.default_state(kind);
      session
        .world
        .set_block(bedside, state, SetBlockFlags::RAW)
        .expect("the chunk is loaded");
      for _ in 0..100 {
        stand(&mut session, block_feet(bedside));
        run(&mut session, 1);
      }
      assert_eq!(session.world.block(bedside), Some(state), "it stands");
      assert_eq!(session.travels(), travels, "{kind:?}");
      assert_eq!(session.dimension(), DimensionId::Aether);
    }
    assert!(session.spawnable_chunks().is_empty());
    for id in session.entities.ids() {
      let entity = session.entities.get(id).expect("it was listed");
      let creature = matches!(entity.kind, EntityKind::Mob(_));
      assert!(!creature, "a creature at {:?}", entity.body.pos);
    }
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_both_distances_end_at_12_chunks_in_the_dream_alone() {
    let dir = scratch("r616_distances");
    let mut session = open(&dir);
    let mut held = |dimension: DimensionId, drawn: u32, live: u32| {
      session.world.dimension = dimension.dimension_type();
      session.render_distance = drawn;
      session.simulation_distance = live;
      let reach = session.load_radius();
      (session.drawn_distance(), session.simulation_distance(), reach)
    };
    let dream = DimensionId::Aether;
    assert_eq!(held(dream, 32, 32), (12, 12, 14));
    assert_eq!(held(dream, 2, 32), (2, 12, 14));
    assert_eq!(held(dream, 32, 2), (12, 2, 14));
    assert_eq!(held(dream, 5, 3), (5, 3, 7));
    assert_eq!(held(DimensionId::End, 32, 32), (32, 32, 34));
    assert_eq!(held(DimensionId::Overworld, 2, 32), (2, 32, 34));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r640_at_least_16_chunks_are_drawn_on_the_way_to_the_stage() {
    let dir = scratch("r640_distances");
    let mut session = open(&dir);
    let drawn = |session: &mut Session, setting: u32| {
      session.render_distance = setting;
      (session.drawn_distance(), session.load_radius())
    };
    session.simulation_distance = 12;
    assert_eq!(drawn(&mut session, 12), (12, 14), "in the land");
    // He waits for the land of the stage.
    let trip = |landing: Landing| Arrival {
      target: BlockPos::new(0, 208, 0),
      axis: Axis::X,
      candidates: Vec::new(),
      landing,
    };
    session.arrival = Some(trip(Landing::Stage));
    for (setting, seen) in [(2, 16), (12, 16), (16, 16), (32, 32)] {
      let reach = seen as i32 + 2;
      assert_eq!(drawn(&mut session, setting), (seen, reach), "{setting}");
    }
    session.arrival = Some(trip(Landing::Quay));
    assert_eq!(drawn(&mut session, 12), (12, 14), "at the harbour");
    session.arrival = None;
    // He falls from it, and stands at the harbour.
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    session.level.dragon.act = DragonAct::Falling;
    assert_eq!(drawn(&mut session, 12), (16, 18), "in the fall");
    session.level.dragon.act = DragonAct::Gone;
    assert_eq!(drawn(&mut session, 12), (12, 14), "it is over");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_twenty_minutes_of_running_on_the_lawn_cost_no_food() {
    let dir = scratch("r616_runs");
    let mut session = dreaming(&dir);
    session.player.health = session.player.max_health();
    // He runs east on the path before the porch, over and over again.
    stand(&mut session, Vec3::new(1.5, 213.0, 10.5));
    run(&mut session, 5);
    let fed = session.player.food;
    let east = PlayerInput {
      forward: 1.0,
      sprint: true,
      jump: true,
      yaw: -90.0,
      ..PlayerInput::default()
    };
    let mut way = 0.0;
    for _ in 0..24_000 {
      let from = session.player.body.pos.x;
      session.tick(&east).expect("ticks");
      way += session.player.body.pos.x - from;
      if session.player.body.pos.x > 12.5 {
        session.player.body.pos.x -= 11.0;
      }
    }
    assert!(way > 2_000.0, "he ran {way} blocks");
    assert_eq!(session.player.food, fed);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r616_dream_rebuild_writes_the_island_anew() {
    let c = Content::get();
    let dir = scratch("r616_rebuild");
    let mut session = open(&dir);
    let refused = Err(CommandError::Failed(NOT_THE_DREAM.to_owned()));
    assert_eq!(command(&mut session, "dream rebuild"), refused);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    let dir = scratch("r616_rebuild_in");
    let mut session = dreaming(&dir);
    // A hole in the lawn, the chest of gear emptied, that of the food gone.
    let hole = BlockPos::new(18, AetherPlan::LAWN, 0);
    put(&mut session, hole, BlockKind::Air);
    let (gear, food) = (AetherPlan.gear_chest(), AetherPlan.food_chest());
    let Some(BlockEntity::Chest(chest)) =
      session.block_entities.get_mut(gear)
    else {
      panic!("the gear lies in a chest");
    };
    assert_eq!(chest.take_all().len(), 8);
    put(&mut session, food, BlockKind::Air);
    run(&mut session, 1);
    assert!(session.block_entities.get(food).is_none());
    let done = command(&mut session, "dream rebuild").expect("it is done");
    assert_eq!(done.lines.len(), 1, "{done:?}");
    let mut seen = 0;
    for chunk in AetherPlan.chunks().positions() {
      let made = session.world.chunk(chunk);
      if made.is_none_or(|c| c.status == ChunkStatus::Terrain) {
        continue;
      }
      for (at, state, _) in AetherPlan.cells_in(chunk, c) {
        assert_eq!(session.world.block(at), Some(state), "{at:?}");
        seen += 1;
      }
    }
    assert!(seen > 10_000, "{seen} cells");
    let slots = |session: &Session, at: BlockPos| -> Vec<ItemStack> {
      let entity = session.block_entities.get(at);
      let Some(BlockEntity::Chest(chest)) = entity else {
        panic!("no chest at {at:?}, but {entity:?}");
      };
      (0..chest.len()).filter_map(|i| chest.slot(i).cloned()).collect()
    };
    assert!(slots(&session, gear).is_empty(), "he has taken it");
    let wanted: Vec<ItemStack> = fixed_stock(ShipStock::HouseFood, c)
      .into_iter()
      .map(|(_, stack)| stack)
      .collect();
    assert_eq!(slots(&session, food), wanted);
    // No neighbour of the chorus was told, so none of its trunks falls.
    let yellow = ChunkPos::new(0, -4);
    assert!(session.world.scheduled_in(yellow).is_empty());
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
