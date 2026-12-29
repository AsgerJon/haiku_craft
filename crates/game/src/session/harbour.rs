//! The harbour of the End ships in the session: its part of each chunk,
//! written once, the wards of the house and of the piers, the fire, the food
//! and the bath of the house (docs/end_ship_design.md, 4.4, 7.10 and 17;
//! R604). Fire, food and bath are those of the house of the dream too
//! (docs/aether_design.md, 5.1 and 8.4; R616).
//!
//! New land has the harbour from the generator. Land that was saved before
//! it existed gets it here, chunk by chunk. The harbour is free ground, on
//! which a player digs and builds, so no block of it can be the mark of a
//! chunk that is done: the list in the level is (`EndRecord::harbour`). A
//! chunk on it is never written again.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_content::{
  BlockKind, BlockStateId, FoodKind, ItemKind, RockKind,
};
use haiku_core::{BlockPos, ChunkPos, ChunkRect, DimensionId, Rgb};
use haiku_gen::{AetherPlan, CellBox};
use haiku_items::{BlockEntity, ItemStack};
use haiku_world::{ChestLoot, SetBlockFlags, ShipStock};

use super::ship_scene::VOICE_REACH;
use super::sleep::{tint_at, WHITE};
use super::{block_centre, Session};
use crate::fixed_stock::fixed_stock;
use crate::game_error::GameError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks between two sounds of the fire while the player is in the house
/// (the End ship design, 16.3; APPROX, R604).
const CRACKLE_TICKS: u32 = 80;

/// The bath in the End, and that of the first dream: the tick in the water
/// at which its light is heard, 20 after the splash, and the picture begins
/// to turn white, and the ticks in which it does (APPROX, R604).
const SLOW_BATH: (u32, u32) = (20, 40);

/// The same for the bath of every later dream, which he takes each night
/// (APPROX, R618).
const QUICK_BATH: (u32, u32) = (10, 20);

/// How much of the white goes in a tick for one who has stepped out, or
/// whose fall has ended: all of it within 10 ticks (APPROX, R604, R618).
const WHITE_CLEARS: f32 = 1.0 / 10.0;

/// The ticks for which the bath of the dream rests under one who has left
/// its screen and still stands in the water (APPROX, R618).
const BATH_RESTS: u32 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the session remembers of the house from tick to tick, of the one at
/// the harbour or of that of the dream (R604, R616). Runtime only.
#[derive(Debug, Default)]
pub(super) struct HarbourWatch {
  /// The ticks that the player has stood in the bath, 0 for one who has
  /// not.
  bath: u32,
  /// The ticks that the bath still rests under one who stays in the water
  /// (`Session::rest_bath`; R618).
  rest: u32,
  /// How white the picture was a tick ago, and how white it is now.
  white: (f32, f32),
  /// The ticks until the fire may be heard again.
  crackle: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The world cell of a corner of a box.
fn corner([x, y, z]: [i32; 3]) -> BlockPos {
  BlockPos::new(x, y, z)
}

/// How white the picture is after `ticks` ticks in a bath that lights and
/// whitens as `SLOW_BATH` says.
fn whiteness(ticks: u32, (lights, whitens): (u32, u32)) -> f32 {
  let lit = ticks.saturating_sub(lights);
  (lit as f32 / whitens as f32).min(1.0)
}

impl HarbourWatch {
  /// The white over the picture at the part `partial` of a tick, `None`
  /// where there is none.
  pub(super) fn veil(&self, partial: f32) -> Option<(Rgb, f32)> {
    let clear = self.white == (0.0, 0.0);
    (!clear).then(|| (WHITE, tint_at(self.white, partial)))
  }
}

impl Session {
  /// Tick step, before the player moves: in the End, writes the harbour into
  /// one more loaded chunk that has not got it, and keeps its fire heard
  /// (R604). The house and the piers are warded with the ships, right after
  /// it (`ward_boxes`, `guard_ships`; R605).
  pub(super) fn tick_harbour(&mut self) {
    if self.dimension != DimensionId::End {
      return;
    }
    if let Some(chunk) = self.next_harbour_chunk() {
      self.lay_harbour(chunk);
    }
    self.tend_fire();
  }

  /// The boxes of the house with its porch and of the four piers, low and
  /// high corner. The ground round the house is free.
  pub(super) fn harbour_wards(&self) -> Vec<(BlockPos, BlockPos)> {
    let plan = self.generator.harbour_plan();
    std::iter::once(plan.house())
      .chain(plan.piers())
      .map(|area| (corner(area.lo), corner(area.hi)))
      .collect()
  }

  /// The `Full` chunk of the harbour that is not on the list and lies
  /// nearest to the player. So the ground under his feet comes first, and
  /// he can change no chunk before it is on the list.
  fn next_harbour_chunk(&self) -> Option<ChunkPos> {
    let done = &self.level.end.harbour;
    let here = BlockPos::containing(self.place()).chunk();
    self
      .generator
      .harbour_plan()
      .chunks()
      .positions()
      .filter(|pos| self.is_full(*pos) && !done.contains(pos))
      .min_by_key(|pos| (pos.chebyshev(here), pos.x, pos.z))
  }

  /// Writes the part of the harbour that lies in the loaded chunk `chunk`,
  /// fills its containers, and puts it on the list, for good.
  ///
  /// Only air and End Stone give way, so nothing that a player has set there
  /// is replaced. A stock is given only where its container stands without
  /// contents, so none is given twice. In new land all of it is there, and
  /// only the list changes.
  ///
  /// The blocks are written with their light and without the work of their
  /// neighbours, as the decoration does.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  fn lay_harbour(&mut self, chunk: ChunkPos) {
    let c = self.world.content();
    let stone = BlockKind::Rock(RockKind::EndStone);
    let bare = [BlockStateId::AIR, c.blocks.default_state(stone)];
    let mut stocks = Vec::new();
    for (at, state, stock) in
      self.generator.harbour_plan().cells_in(chunk, c)
    {
      let old = self.world.block(at).expect("the chunk is loaded");
      if old != state && bare.contains(&old) {
        self
          .world
          .set_block(at, state, SetBlockFlags::LIGHT)
          .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
      }
      stocks.extend(stock.map(|stock| (at, state, stock)));
    }
    for (at, state, stock) in stocks {
      let now = self.world.block(at).expect("the chunk is loaded");
      let stands = c.blocks.kind_of(now) == c.blocks.kind_of(state);
      if stands && self.block_entities.get(at).is_none() {
        self.fill_at(at, ChestLoot::Ship(stock));
      }
    }
    self.level.end.harbour.push(chunk);
  }

  /// Whether every chunk of the house has its part of it.
  pub(super) fn house_stands(&self) -> bool {
    let house = self.generator.harbour_plan().house();
    let chunks = ChunkRect {
      lo: corner(house.lo).chunk(),
      hi: corner(house.hi).chunk(),
    };
    let done = &self.level.end.harbour;
    chunks.positions().all(|pos| done.contains(&pos))
  }

  /// Whether the player is where the house belongs, in a chunk that has not
  /// got its part of it yet. He is not ticked until it has: a save that
  /// closed in the black has him at the bedside, and in land of an older
  /// version there is no floor yet (R604).
  ///
  /// Not a dead one, as in `trip_holds_him`: he lies still without a floor
  /// too, and his own tick has to report his death.
  pub(super) fn awaits_house(&self) -> bool {
    !self.player.dead
      && self.is_in_house()
      && !self.level.end.harbour.contains(&self.player_chunk())
  }

  /// Whether the player's feet are in the box of the house and its porch.
  fn is_in_house(&self) -> bool {
    let feet = BlockPos::containing(self.player.body.pos);
    self.dimension == DimensionId::End
      && self.generator.harbour_plan().house().contains(feet)
  }

  /// The fire of the house that the player is in, once the house stands:
  /// that at the harbour, or that of the dream, which is there with its
  /// land (R616).
  fn fire_at_hand(&self) -> Option<BlockPos> {
    if self.world.dimension.dream {
      let feet = BlockPos::containing(self.player.body.pos);
      let within = AetherPlan.house().contains(feet);
      return within.then(|| AetherPlan.fire());
    }
    let within = self.is_in_house() && self.house_stands();
    within.then(|| self.generator.harbour_plan().fire())
  }

  /// Lets the fire crackle while the player is in the house: at once when he
  /// comes in or wakes there, and again every `CRACKLE_TICKS` ticks. It
  /// lies 18 blocks from the bed and carries 16, so it is heard near him,
  /// from its side.
  ///
  /// The way into the dream has a loading screen, so there the fire waits
  /// until his eyes open (R616).
  pub(super) fn tend_fire(&mut self) {
    let hidden = self.curtain && self.world.dimension.dream;
    let left = self.harbour.crackle.saturating_sub(1);
    self.harbour.crackle = if hidden { 0 } else { left };
    let silent = self.arrival.is_some() || hidden;
    if silent || self.harbour.crackle > 0 {
      return;
    }
    let Some(fire) = self.fire_at_hand() else {
      return;
    };
    self.harbour.crackle = CRACKLE_TICKS;
    let place = VoicePlace::Toward(block_centre(fire), VOICE_REACH);
    self.play_sound(Sound::FireCrackle, place);
  }

  /// The food chest of the house in this dimension, of the dream or of the
  /// harbour (R616).
  ///
  /// # Panics
  ///
  /// In a dimension without such a house.
  fn food_at(&self) -> BlockPos {
    if self.world.dimension.dream {
      AetherPlan.food_chest()
    } else {
      self.generator.harbour_plan().food_chest()
    }
  }

  /// Fills the food chest of the house again when nothing is left in it:
  /// for one who has sailed (docs/aether_design.md, 8.2; R604, R618).
  pub(super) fn refill_food(&mut self) {
    let c = self.world.content();
    self.serve(fixed_stock(ShipStock::HouseFood, c));
  }

  /// Lays a breakfast into the food chest of the house when nothing is left
  /// in it: for one who has only slept in a bed, so that a bed each night is
  /// no source of food (docs/aether_design.md, 8.2; APPROX, R618).
  pub(super) fn lay_breakfast(&mut self) {
    let c = self.world.content();
    let meal = |food: FoodKind, count: u8| {
      ItemStack::of(ItemKind::Food(food), count, c)
    };
    let bread = meal(FoodKind::Bread, 2);
    self.serve(vec![(0, bread), (1, meal(FoodKind::Apple, 1))]);
  }

  /// Puts `meal` into the food chest, each stack into its slot, unless
  /// something lies in it. The house is warded, so the chest is there unless
  /// a command took it.
  fn serve(&mut self, meal: Vec<(usize, ItemStack)>) {
    let at = self.food_at();
    let Some(BlockEntity::Chest(chest)) = self.block_entities.get_mut(at)
    else {
      return;
    };
    if (0..chest.len()).any(|i| chest.slot(i).is_some()) {
      return;
    }
    for (slot, stack) in meal {
      *chest.slot_mut(slot) = Some(stack);
    }
  }

  /// Tick step, before that of the portals: the bath of the house. In the
  /// End it takes the player out as the exit portal does (the End ship
  /// design, 17.3; R604). In the dream he picks there where he wakes
  /// (docs/aether_design.md, 8.4; R618).
  ///
  /// His first tick in the water splashes. Then its light is heard, the
  /// picture turns white, and in the full white it leads him on. Stepping
  /// out before stops it, and the picture clears. The white of a fall off
  /// the island is made and cleared here too.
  ///
  /// It does not count under one who is on his way already.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when saving the End fails.
  pub(super) fn tick_bath(&mut self) -> Result<(), GameError> {
    let bathes = self.dream_trip.is_none() && self.is_bathing();
    let rest = if bathes { self.harbour.rest } else { 0 };
    let ticks = if bathes && rest == 0 {
      self.harbour.bath + 1
    } else {
      0
    };
    let times = self.bath_times();
    let was = self.harbour.white.1;
    let white = whiteness(ticks, times)
      .max(self.white_of_a_fall())
      .max(was - WHITE_CLEARS);
    self.harbour.white = (was, white);
    self.harbour.bath = ticks;
    self.harbour.rest = rest.saturating_sub(1);
    if ticks == 1 {
      self.play_sound(Sound::BathSplash, self.at_his_feet());
    }
    if ticks == times.0 {
      self.play_sound(Sound::BathLight, self.at_his_feet());
    }
    if ticks == times.0 + times.1 {
      if self.dimension == DimensionId::Aether {
        self.begin_choosing();
        return Ok(());
      }
      return self.leave_end();
    }
    Ok(())
  }

  /// The ticks to the light of the bath and those of its white. From the
  /// second dream on they are short, since he knows it by then. That of the
  /// harbour in the End is as it was.
  fn bath_times(&self) -> (u32, u32) {
    let later =
      self.dimension == DimensionId::Aether && !self.is_first_dream();
    if later {
      QUICK_BATH
    } else {
      SLOW_BATH
    }
  }

  /// Lets the bath rest, for one who does not wake yet though it was white:
  /// it clears, and counts again when he has left the water, or after
  /// `BATH_RESTS` ticks more in it. So nobody waits in it for ever, and
  /// nobody is asked again at once (docs/aether_design.md, 8.4; R618).
  pub(super) fn rest_bath(&mut self) {
    self.harbour.bath = 0;
    self.harbour.rest = BATH_RESTS;
  }

  /// The boxes of the water that counts as a bath in this dimension: that of
  /// the house at the harbour, and in the dream that of its house and the
  /// pool on the lawn (R616).
  fn baths(&self) -> Vec<CellBox> {
    match self.dimension {
      DimensionId::End => vec![self.generator.harbour_plan().bath()],
      DimensionId::Aether => vec![AetherPlan.bath(), AetherPlan.pool()],
      DimensionId::Overworld | DimensionId::Nether => Vec::new(),
    }
  }

  /// Whether a living player stands in the water of a bath.
  fn is_bathing(&self) -> bool {
    if self.arrival.is_some() || self.player.dead {
      return false;
    }
    let feet = BlockPos::containing(self.player.body.pos);
    if !self.baths().iter().any(|bath| bath.contains(feet)) {
      return false;
    }
    let blocks = &self.world.content().blocks;
    let state = self.world.block(feet);
    state.is_some_and(|s| blocks.kind_of(s) == BlockKind::Water)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::Content;
  use haiku_core::{DimensionHeights, DragonAct, Vec3};
  use haiku_gen::HarbourPlan;
  use haiku_items::Container;
  use haiku_player::world_spawn_spot;
  use haiku_world::{Chunk, ChunkStatus};

  use super::super::filled_entity;
  use super::super::menu_tests::dropped;
  use super::super::stronghold_fixture::{
    open, reopen, run, run_until, scratch, stand,
  };
  use super::super::travel::block_feet;
  use super::*;
  use crate::arrival::Landing;
  use crate::chunk_budget::ChunkBudget;
  use crate::command::Command;

  /// A session in the End with no chunk loaded, and the plan of its harbour.
  /// The dragon is gone, so no stage is raised over it (R644).
  fn in_the_end(dir: &Path) -> (Session, HarbourPlan) {
    let mut session = open(dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    session.level.dragon.act = DragonAct::Gone;
    session.story.act = DragonAct::Gone;
    let plan = session.generator.harbour_plan();
    (session, plan)
  }

  /// Loads an empty chunk of `status` at `pos`: land that was saved before
  /// the harbour existed.
  fn load_old(session: &mut Session, pos: ChunkPos, status: ChunkStatus) {
    let mut chunk = Chunk::new(pos, DimensionHeights::END);
    chunk.status = status;
    session.world.insert_chunk(chunk);
  }

  /// Loads the chunk at `pos` as new land has it, `Full` and without
  /// contents in its containers.
  fn load_new(session: &mut Session, pos: ChunkPos) {
    let mut chunk = session.generator.generate_terrain(pos);
    chunk.status = ChunkStatus::Full;
    session.world.insert_chunk(chunk);
  }

  /// Writes `kind` at `at`, without light or neighbours.
  fn put(session: &mut Session, at: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    session
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// The kind of the block at `at`, whose chunk is loaded.
  fn kind(session: &Session, at: BlockPos) -> BlockKind {
    let state = session.world.block(at).expect("the chunk is loaded");
    Content::get().blocks.kind_of(state)
  }

  /// The cells of the harbour in the chunks round the house, with stocks.
  fn cells_round_the_house(
    plan: &HarbourPlan,
  ) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)> {
    let c = Content::get();
    ChunkRect::around(plan.bedside().chunk(), 2)
      .positions()
      .flat_map(|pos| plan.cells_in(pos, c))
      .collect()
  }

  /// Ticks the harbour until the house stands.
  fn build(session: &mut Session) {
    let mut ticks = 0;
    while !session.house_stands() {
      assert!(ticks < 25, "the chunks of the house come first");
      session.tick_harbour();
      ticks += 1;
    }
  }

  /// Checks that each container of the house has the contents of its stock.
  fn assert_stocks(session: &Session, plan: &HarbourPlan) {
    let c = Content::get();
    let mut count = 0;
    for (at, state, stock) in cells_round_the_house(plan) {
      let Some(stock) = stock else {
        continue;
      };
      let loot = ChestLoot::Ship(stock);
      let (seed, kind) = (session.world.seed, c.blocks.kind_of(state));
      let want = filled_entity(loot, seed, at, kind, c, false);
      assert_eq!(session.block_entities.get(at), Some(&want), "{stock:?}");
      count += 1;
    }
    assert_eq!(count, 5, "two chests and three stands");
  }

  /// The slots of the food chest.
  fn food<'a>(
    session: &'a mut Session,
    plan: &HarbourPlan,
  ) -> &'a mut Container {
    match session.block_entities.get_mut(plan.food_chest()) {
      Some(BlockEntity::Chest(chest)) => chest,
      other => panic!("no food chest, but {other:?}"),
    }
  }

  /// Whether nothing lies in `chest`.
  fn is_bare(chest: &Container) -> bool {
    (0..chest.len()).all(|i| chest.slot(i).is_none())
  }

  #[test]
  fn r604_old_land_gets_the_house_and_each_of_its_stocks_once() {
    for (tag, status) in [
      ("r604_terrain", ChunkStatus::Terrain),
      ("r604_decorated", ChunkStatus::Decorated),
      ("r604_full", ChunkStatus::Full),
    ] {
      let dir = scratch(tag);
      let (mut session, plan) = in_the_end(&dir);
      stand(&mut session, block_feet(plan.bedside()));
      // All land within the load radius, so no worker is asked for any.
      let here = session.player_chunk();
      let land = ChunkRect::around(here, session.load_radius());
      for pos in land.positions() {
        load_old(&mut session, pos, status);
      }
      assert!(session.awaits_house(), "he has no floor yet");
      // The chunk steps end the decoration and the finishing.
      session.update_chunks().expect("the chunk steps run");
      assert!(session.block_entities.positions().is_empty(), "{tag}");
      session.tick_harbour();
      assert!(!session.awaits_house(), "his own chunk comes first");
      build(&mut session);
      for (at, state, _) in cells_round_the_house(&plan) {
        if plan.house().contains(at) {
          assert_eq!(session.world.block(at), Some(state), "{at:?}");
        }
      }
      assert_stocks(&session, &plan);
      // He empties a chest, and it is not filled a second time.
      assert_eq!(food(&mut session, &plan).take_all().len(), 5);
      for _ in 0..30 {
        session.tick_harbour();
      }
      assert!(is_bare(food(&mut session, &plan)), "{tag}");
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r604_new_land_changes_nothing_but_the_list() {
    let dir = scratch("r604_new_land");
    let (mut session, plan) = in_the_end(&dir);
    stand(&mut session, block_feet(plan.bedside()));
    let here = session.player_chunk();
    load_new(&mut session, here);
    let chunk = session.world.chunk_mut(here).expect("it is loaded");
    chunk.dirty = false;
    let before = chunk.clone();
    session.tick_harbour();
    assert_eq!(session.level.end.harbour, [here]);
    assert_eq!(session.world.chunk(here), Some(&before));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_a_pit_through_a_chunk_of_the_harbour_is_there_after_a_save() {
    let c = Content::get();
    for (tag, old) in [("r604_pit_new", false), ("r604_pit_old", true)] {
      let dir = scratch(tag);
      let (mut session, plan) = in_the_end(&dir);
      // Bare ground between the house and the rim, on which the town has
      // nothing either (R642).
      let ground = session.generator.harbour().centre().add(44, 1, -14);
      stand(&mut session, block_feet(ground));
      let pit = ground.chunk();
      if old {
        load_old(&mut session, pit, ChunkStatus::Full);
      } else {
        load_new(&mut session, pit);
      }
      session.tick_harbour();
      assert_eq!(session.level.end.harbour, [pit]);
      let cells = plan.cells_in(pit, c);
      assert!(cells.len() > 2_000, "a chunk full of stone");
      for &(at, state, _) in &cells {
        assert_eq!(session.world.block(at), Some(state), "{tag}: {at:?}");
        put(&mut session, at, BlockKind::Air);
      }
      let is_open = |session: &Session| {
        cells
          .iter()
          .all(|cell| kind(session, cell.0) == BlockKind::Air)
      };
      for _ in 0..3 {
        session.tick_harbour();
      }
      assert!(is_open(&session), "{tag}: no stone comes for free");
      session.close().expect("the world is saved");
      let mut again = reopen(&dir);
      assert_eq!(again.level.end.harbour, [pit], "{tag}");
      again
        .fill_missing(pit, 0, &mut ChunkBudget::unlimited())
        .expect("the chunk reads");
      for _ in 0..3 {
        again.tick_harbour();
      }
      assert!(is_open(&again), "{tag}: after a load");
      drop(again);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r604_nothing_that_a_player_has_set_is_replaced() {
    let dir = scratch("r604_his_blocks");
    let (mut session, plan) = in_the_end(&dir);
    stand(&mut session, block_feet(plan.bedside()));
    let land = ChunkRect::around(plan.bedside().chunk(), 2);
    for pos in land.positions() {
      load_old(&mut session, pos, ChunkStatus::Full);
    }
    // A stone of his in the place of the bare stand and one in the water, a
    // chest of his with a diamond in that of the food, and End Stone of his
    // over the fire.
    let cobble = BlockKind::Rock(RockKind::Cobblestone);
    let water = corner(plan.bath().lo);
    for at in [plan.bare_lectern(), water] {
      put(&mut session, at, cobble);
    }
    put(&mut session, plan.food_chest(), BlockKind::Chest);
    let mut his = Container::new(27);
    let diamond = ItemStack::of(ItemKind::Diamond, 1, Content::get());
    *his.slot_mut(9) = Some(diamond);
    let his = BlockEntity::Chest(his);
    session.block_entities.insert(plan.food_chest(), his.clone());
    let over = plan.fire().add(0, 1, 0);
    put(&mut session, over, BlockKind::Rock(RockKind::EndStone));
    build(&mut session);
    assert_eq!(kind(&session, plan.bare_lectern()), cobble);
    assert_eq!(kind(&session, water), cobble);
    let entity = session.block_entities.get(plan.bare_lectern());
    assert_eq!(entity, None, "no book goes into a stone");
    let kept = session.block_entities.get(plan.food_chest());
    assert_eq!(kept, Some(&his));
    let bricks = BlockKind::Rock(RockKind::Bricks);
    assert_eq!(kind(&session, over), bricks, "End Stone gives way");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_the_house_and_the_piers_are_warded_and_the_ground_is_free() {
    let dir = scratch("r604_wards");
    let (mut session, plan) = in_the_end(&dir);
    let centre = session.generator.harbour().centre();
    let porch = centre.add(0, 0, 8);
    assert!(!session.world.is_warded(plan.bed()), "a new world has none");
    session.guard_ships();
    for at in [plan.bed(), porch, plan.food_chest(), plan.fire()] {
      assert!(session.world.is_warded(at), "{at:?}");
    }
    // The four piers go on from the rim, which is free as all the ground is.
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
      for (away, warded) in [(70, true), (104, true), (40, false)] {
        let at = centre.add(away * dx, 0, away * dz);
        assert_eq!(session.world.is_warded(at), warded, "{at:?}");
      }
    }
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens");
    session.tick_ship();
    assert!(!session.world.is_warded(plan.bed()), "the End alone");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_the_food_is_filled_again_when_all_of_it_is_eaten() {
    let dir = scratch("r604_food");
    let (mut session, plan) = in_the_end(&dir);
    let apple = haiku_content::FoodKind::Apple;
    let apple = ItemStack::of(ItemKind::Food(apple), 1, Content::get());
    let mut chest = Container::new(27);
    *chest.slot_mut(20) = Some(apple);
    let left = BlockEntity::Chest(chest);
    session.block_entities.insert(plan.food_chest(), left.clone());
    session.refill_food();
    let kept = session.block_entities.get(plan.food_chest());
    assert_eq!(kept, Some(&left), "an apple is left");
    food(&mut session, &plan).take_all();
    session.refill_food();
    let wanted = fixed_stock(ShipStock::HouseFood, Content::get());
    let chest = food(&mut session, &plan);
    let full = (0..chest.len()).filter(|&i| chest.slot(i).is_some());
    assert_eq!(full.count(), wanted.len());
    for (slot, stack) in &wanted {
      assert_eq!(chest.slot(*slot), Some(stack));
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_the_fire_crackles_every_80_ticks_for_one_in_the_house() {
    let dir = scratch("r604_fire");
    let (mut session, plan) = in_the_end(&dir);
    session.level.end.harbour = plan.chunks().positions().collect();
    let bedside = block_feet(plan.bedside());
    stand(&mut session, bedside);
    let mut heard = Vec::new();
    for tick in 0..200 {
      let before = session.sound_count;
      session.tick_harbour();
      if session.sound_count > before {
        heard.push(tick);
      }
    }
    assert_eq!(heard, [0, 80, 160]);
    // Out in the open it is not heard, however long he waits.
    stand(&mut session, bedside + Vec3::new(0.0, 0.0, 30.0));
    let before = session.sound_count;
    for _ in 0..200 {
      session.tick_harbour();
    }
    assert_eq!(session.sound_count, before);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_the_bath_turns_white_and_leads_out_of_the_end() {
    let dir = scratch("r604_bath");
    let (mut session, plan) = in_the_end(&dir);
    let water = corner(plan.bath().lo);
    load_new(&mut session, water.chunk());
    let beside = block_feet(plan.bedside());
    let tick = |session: &mut Session, feet: Vec3, ticks: u32| {
      for _ in 0..ticks {
        stand(session, feet);
        session.tick_bath().expect("the End is saved");
      }
    };
    tick(&mut session, beside, 1);
    assert_eq!(session.sound_count, 0);
    tick(&mut session, block_feet(water), 1);
    assert_eq!(session.sound_count, 1, "the splash");
    tick(&mut session, block_feet(water), 18);
    assert_eq!(session.sound_count, 1);
    tick(&mut session, block_feet(water), 1);
    assert_eq!(session.sound_count, 2, "the light");
    assert_eq!(session.veil(1.0), None, "the picture is clear");
    tick(&mut session, block_feet(water), 20);
    assert_eq!(session.veil(1.0), Some((WHITE, 0.5)));
    // He steps out, and the picture clears within 10 ticks.
    tick(&mut session, beside, 1);
    let (_, white) = session.veil(1.0).expect("it does not jump");
    assert!((white - 0.4).abs() < 1e-5, "{white}");
    tick(&mut session, beside, 9);
    assert_eq!(session.veil(1.0), None);
    // Back in the water he needs the whole time anew.
    tick(&mut session, block_feet(water), 59);
    assert_eq!(session.dimension(), DimensionId::End);
    assert!(!session.arriving());
    tick(&mut session, block_feet(water), 1);
    assert_eq!(session.dimension(), DimensionId::Overworld);
    let landing = session.arrival.as_ref().map(|trip| trip.landing);
    assert_eq!(landing, Some(Landing::Spawn), "as out of the exit portal");
    session.close().expect("closes");
  }

  #[test]
  fn r604_a_death_before_the_house_is_there_is_told_in_the_next_tick() {
    let dir = scratch("r604_dies_on_the_way");
    let (mut session, plan) = in_the_end(&dir);
    let diamonds = ItemStack::of(ItemKind::Diamond, 5, Content::get());
    *session.player.inventory.slot_mut(0) = Some(diamonds.clone());
    // A save of an older version may have him there (R604), and nobody holds
    // a dead man still.
    stand(&mut session, block_feet(plan.bedside()));
    assert!(session.awaits_house());
    Command::parse("kill", Content::get())
      .expect("the command reads")
      .execute(&mut session)
      .expect("the command runs");
    assert!(session.player.dead && !session.awaits_house());
    // The whole tick, since it decides who is held still.
    run(&mut session, 1);
    assert!(session.level.end.harbour.is_empty(), "no land is there yet");
    assert_eq!(dropped(&session), [diamonds]);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_the_house_at_the_harbour_stands_and_its_bath_leads_home() {
    // As one who has gone there on foot, or whose save has him there. Nobody
    // wakes in it any more (docs/aether_design.md, 9.4; R618).
    let dir = scratch("r604_house_on_foot");
    let (mut session, plan) = in_the_end(&dir);
    session.world.rules.spawn_mobs = false;
    let beside = block_feet(plan.bedside());
    run_until(&mut session, "the house", Some(beside), |s| {
      s.house_stands() && s.ring_full(plan.bedside().chunk(), 2)
    });
    assert_stocks(&session, &plan);
    stand(&mut session, beside);
    run(&mut session, 5);
    let feet = session.player.body.pos;
    assert!((feet - beside).length() < 0.01, "he stands at {feet:?}");
    // In his later dreams the bath is quick. This one is as it was.
    session.level.dream.dreams = 5;
    assert_eq!(session.bath_times(), SLOW_BATH);
    // Into the bath, and home.
    stand(&mut session, block_feet(corner(plan.bath().lo)));
    run_until(&mut session, "the way home", None, |s| {
      s.dimension() == DimensionId::Overworld
    });
    run_until(&mut session, "the landing", None, |s| !s.arriving());
    let spot = world_spawn_spot(&session.world).expect("a safe spot");
    let feet = session.player.body.pos;
    assert!((feet.x - spot.x).hypot(feet.z - spot.z) < 0.5, "{feet:?}");
    session.close().expect("closes");
  }

  #[test]
  fn r616_the_bath_and_the_pool_of_the_dream_lead_out_of_it() {
    let pool = AetherPlan.pool();
    let waters = [
      ("r616_bath", corner(AetherPlan.bath().lo)),
      ("r616_pool", corner(pool.lo).add(2, 0, 2)),
    ];
    for (tag, water) in waters {
      let dir = scratch(tag);
      let mut session = open(&dir);
      Command::parse("dream", Content::get())
        .expect("the command reads")
        .execute(&mut session)
        .expect("the command runs");
      // His eyes have to be open, or their black lies over the white.
      run_until(&mut session, "the dream", None, |s| {
        let there = s.dimension() == DimensionId::Aether && !s.arriving();
        there && s.veil(1.0).is_none()
      });
      stand(&mut session, block_feet(water));
      run(&mut session, 59);
      let feet = session.player.body.pos;
      assert_eq!(session.dimension(), DimensionId::Aether, "{feet:?}");
      let (colour, share) = session.veil(1.0).expect("it is white");
      assert!(colour == WHITE && share > 0.9, "{colour:?} {share}");
      run(&mut session, 1);
      assert!(session.is_choosing(), "{tag}: he picks where he wakes");
      session.wake_at(session.first_home());
      run(&mut session, 1);
      assert_eq!(session.dimension(), DimensionId::Overworld, "{tag}");
      assert!(session.arriving(), "his land is not there yet");
      session.close().expect("closes");
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r616_the_food_chest_is_that_of_the_house_he_is_in() {
    let dir = scratch("r616_food");
    let (mut session, plan) = in_the_end(&dir);
    assert_eq!(session.food_at(), plan.food_chest());
    session
      .switch_dimension(DimensionId::Aether)
      .expect("the dream opens");
    let at = AetherPlan.food_chest();
    assert_eq!(session.food_at(), at);
    let bare = BlockEntity::Chest(Container::new(27));
    session.block_entities.insert(at, bare);
    session.refill_food();
    let Some(BlockEntity::Chest(chest)) = session.block_entities.get(at)
    else {
      panic!("the chest is there");
    };
    assert!(!is_bare(chest));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// A session in the dream of the number `dreams`, whose land is there and
  /// in which the player stands beside the bed, and the place of one who
  /// stands in the water of the bath.
  fn in_the_dream(dir: &Path, dreams: u32) -> (Session, Vec3) {
    let mut session = open(dir);
    session.world.rules.spawn_mobs = false;
    session.level.dream.dreams = dreams;
    session
      .switch_dimension(DimensionId::Aether)
      .expect("the dream opens");
    let beside = block_feet(AetherPlan.bedside());
    run_until(&mut session, "the house", Some(beside), |s| {
      s.ring_full(s.player_chunk(), 2)
    });
    (session, block_feet(corner(AetherPlan.bath().lo)))
  }

  #[test]
  fn r618_the_bath_of_a_later_dream_is_quicker() {
    for (dreams, lights, opens) in [(1, 20, 60), (2, 10, 30), (9, 10, 30)] {
      let dir = scratch("r618_bath_times");
      let (mut session, water) = in_the_dream(&dir, dreams);
      let mut heard = Vec::new();
      let mut ticks = 0;
      // Where there is no screen yet it leads home at once.
      while session.dream_trip.is_none() && !session.is_choosing() {
        assert!(ticks < 100, "dream {dreams}: it never opens");
        let count = session.sound_count;
        stand(&mut session, water);
        session.tick_bath().expect("nothing is saved");
        ticks += 1;
        if session.sound_count > count {
          heard.push(ticks);
        }
      }
      assert_eq!(ticks, opens, "dream {dreams}");
      assert_eq!(heard, [1, lights], "splash and light, dream {dreams}");
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r618_the_bath_rests_until_he_leaves_it_or_for_100_ticks() {
    let dir = scratch("r618_bath_rests");
    let (mut session, water) = in_the_dream(&dir, 2);
    let beside = block_feet(AetherPlan.bedside());
    let tick = |session: &mut Session, feet: Vec3, ticks: u32| {
      for _ in 0..ticks {
        stand(session, feet);
        session.tick_bath().expect("nothing is saved");
      }
    };
    tick(&mut session, water, 29);
    let white = |s: &Session| s.harbour.white.1;
    assert!(white(&session) > 0.9);
    session.rest_bath();
    tick(&mut session, water, 10);
    assert_eq!(white(&session), 0.0, "it clears within 10 ticks");
    tick(&mut session, water, 90);
    assert_eq!(session.harbour.bath, 0, "it rests for 100 ticks");
    tick(&mut session, water, 1);
    assert_eq!(session.harbour.bath, 1, "and counts anew");
    // One who leaves the water need not wait.
    session.rest_bath();
    tick(&mut session, water, 5);
    assert_eq!(session.harbour.bath, 0);
    tick(&mut session, beside, 1);
    tick(&mut session, water, 1);
    assert_eq!(session.harbour.bath, 1);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_an_empty_food_chest_gets_a_breakfast_and_no_more() {
    let dir = scratch("r618_breakfast");
    let (mut session, _) = in_the_dream(&dir, 1);
    let c = Content::get();
    let at = AetherPlan.food_chest();
    let held = |session: &Session, food: FoodKind| -> u32 {
      let Some(BlockEntity::Chest(chest)) = session.block_entities.get(at)
      else {
        panic!("the chest of the house has its contents");
      };
      let stacks = (0..chest.len()).filter_map(|i| chest.slot(i));
      stacks
        .filter(|stack| stack.def(c).kind == ItemKind::Food(food))
        .map(|stack| u32::from(stack.count))
        .sum()
    };
    let bread = held(&session, FoodKind::Bread);
    assert!(bread > 2, "what the house was built with");
    session.lay_breakfast();
    assert_eq!(held(&session, FoodKind::Bread), bread, "not empty yet");
    let empty = |session: &mut Session| {
      let entity = session.block_entities.get_mut(at);
      let Some(BlockEntity::Chest(chest)) = entity else {
        panic!("the chest is there");
      };
      chest.take_all();
    };
    empty(&mut session);
    session.lay_breakfast();
    assert_eq!(held(&session, FoodKind::Bread), 2);
    assert_eq!(held(&session, FoodKind::Apple), 1);
    empty(&mut session);
    session.refill_food();
    assert_eq!(held(&session, FoodKind::Bread), bread, "after a voyage");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
