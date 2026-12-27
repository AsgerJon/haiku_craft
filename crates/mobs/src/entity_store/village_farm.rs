//! The work of the farmers of the store: harvest, planting, bone meal, and
//! the composter (villager document, 8.2; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, ItemKind, Profession, PropertyKey, SeedKind,
};
use haiku_core::{BlockPos, EntityId, Vec3};
use haiku_items::ItemStack;
use haiku_player::Body;
use haiku_world::{BreakContext, SetBlockFlags, World};

use super::EntityStore;
use crate::errand::Errand;
use crate::field_work::FieldWork;
use crate::goal::{at_work, beside_crop, Goal};
use crate::mob_tick_context::MobTickContext;
use crate::purpose::Purpose;
use crate::stand::feet_cell;
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far a farmer looks for farmland, in cells sideways and in cells up or
/// down from the ground it stands on (villager document, 8.2, marked (V)
/// there).
const FIELD: (i32, i32) = (4, 2);

/// How far it works, in the same way: the cells next to it (8.2).
const ARM: (i32, i32) = (1, 1);

/// Ticks between two works of one farmer in its field (APPROX).
pub(super) const FARM_PACE: u64 = 20;

/// Ticks between two uses of the composter while it stands there (APPROX:
/// the document says "at the composter"). A visit to the job site lasts at
/// least as long.
const COMPOST_PACE: u64 = 100;

/// The seeds of each kind that it keeps (8.2, marked (V) there).
const KEPT_SEEDS: u32 = 10;

/// The most seeds that go into the composter in one use of it (APPROX).
const MOST_SEEDS: u32 = 10;

/// One time in so many it goes to its composter though work waits in the
/// field, so that it bakes and restocks (APPROX).
const HOME_ODDS: u32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// One tick of the farm work of the villager `id` during its work period
  /// (villager document, 8.2): every 20 ticks it does one work at a cell
  /// next to it, the nearest first, and every 100 ticks it uses its
  /// composter when it stands there. Does nothing for another profession.
  pub(super) fn farm(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    if !is_farmer(villager) {
      return;
    }
    let beat = ctx.world.game_time + u64::from(id.0);
    let feet = feet_cell(body.pos);
    if beat.is_multiple_of(COMPOST_PACE) {
      let site = villager.places.site.filter(|at| at_work(feet, *at));
      if let Some(site) = site {
        self.use_composter(villager, site, body.pos, ctx);
      }
    }
    if beat.is_multiple_of(FARM_PACE) {
      let next = chores(ctx.world, villager, feet, ARM)
        .into_iter()
        .min_by_key(|&(cell, work)| (cell.distance_sq(feet), work));
      if let Some((cell, work)) = next {
        self.do_chore(villager, cell, work, ctx);
      }
    }
  }

  /// Does the `work` that waits at the crop cell `cell`, and turns the
  /// farmer to it. What a harvest drops falls to the ground there (8.2) and
  /// is picked up as anything else.
  ///
  /// # Panics
  ///
  /// When the work does not wait there any more: `work_at` has just found
  /// it.
  fn do_chore(
    &mut self,
    villager: &mut Villager,
    cell: BlockPos,
    work: FieldWork,
    ctx: &mut MobTickContext<'_>,
  ) {
    let c = self.content;
    villager.day.facing = Some(cell.center());
    match work {
      FieldWork::Harvest => {
        let how = BreakContext {
          tool_correct: true,
          shears: false,
          drop_items: true,
        };
        let broken = ctx
          .world
          .break_block(cell, how)
          .expect("a crop in a loaded chunk breaks");
        let stacks = broken
          .drops
          .iter()
          .map(|part| ItemStack::new(part.item, part.count, c))
          .collect();
        self.drop_stacks(cell.center(), stacks, ctx.rng);
      }
      FieldWork::Plant => {
        let (slot, crop) =
          villager.plantable(c).expect("it holds something to plant");
        let young = c.blocks.default_state(crop);
        ctx
          .world
          .set_block(cell, young, SetBlockFlags::DEFAULT)
          .expect("the cell was read a moment ago");
        villager
          .pack
          .take_one(slot)
          .expect("the slot holds what it plants");
        villager.day.unsaved = true;
      }
      FieldWork::Nourish => {
        let grown = ctx.world.apply_bone_meal(cell);
        assert!(grown, "a crop that is not fully grown takes bone meal");
        let used = villager.use_up(ItemKind::BoneMeal, 1, c);
        assert!(used, "the farmer holds bone meal");
        villager.day.unsaved = true;
      }
    }
  }

  /// One use of the composter at `site`, beside which the farmer stands with
  /// its feet at `feet` (villager document, 8.2): it bakes its wheat, puts
  /// up to 10 surplus seeds in, and takes the bone meal when there is one. A
  /// bone meal without room falls to its feet.
  fn use_composter(
    &mut self,
    villager: &mut Villager,
    site: BlockPos,
    feet: Vec3,
    ctx: &mut MobTickContext<'_>,
  ) {
    let c = self.content;
    let mut changed = villager.bake(c) > 0;
    let mut room = MOST_SEEDS;
    for seed in [SeedKind::Wheat, SeedKind::Beetroot] {
      let seed = ItemKind::Seeds(seed);
      while room > 0
        && villager.count_of(seed, c) > KEPT_SEEDS
        && ctx.world.compost(site)
      {
        let used = villager.use_up(seed, 1, c);
        assert!(used, "the seeds were counted");
        room -= 1;
        changed = true;
      }
    }
    if ctx.world.take_compost(site) {
      let meal = ItemStack::of(ItemKind::BoneMeal, 1, c);
      if let Some(rest) = villager.stow(meal, c) {
        self.drop_stacks(feet, vec![rest], ctx.rng);
      }
      changed = true;
    }
    if changed {
      villager.day.unsaved = true;
    }
  }
}

/// The next walk of a farmer that stands, during its work period: to a crop
/// cell with work within 4 cells sideways and 2 up or down (villager
/// document, 8.2). `site` is its composter, if it can go there. `None` when
/// no work waits, when it goes to its composter first, and for another
/// profession, which draws no random number.
///
/// APPROX: work next to it comes first, and else the cell is chosen at
/// random. A farmer that always went to the nearest cell would stand for
/// good before one that it cannot reach.
pub(super) fn field_errand(
  villager: &Villager,
  site: Option<BlockPos>,
  body: &Body,
  ctx: &mut MobTickContext<'_>,
) -> Option<Errand> {
  if !is_farmer(villager) {
    return None;
  }
  let feet = feet_cell(body.pos);
  let away = site.is_some_and(|at| !at_work(feet, at));
  if away && ctx.rng.below(HOME_ODDS) == 0 {
    return None;
  }
  let all = chores(ctx.world, villager, feet, FIELD);
  let here = all.iter().find(|(cell, _)| beside_crop(feet, *cell));
  let (cell, _) = match here {
    Some(chore) => *chore,
    None if all.is_empty() => return None,
    None => {
      let n = u32::try_from(all.len()).expect("a field has few cells");
      all[ctx.rng.below(n) as usize]
    }
  };
  Some(Errand {
    goal: Goal::AtCrop(cell),
    purpose: Purpose::Stroll,
  })
}

/// Whether the villager is a farmer.
pub(super) fn is_farmer(villager: &Villager) -> bool {
  villager.job().profession() == Some(Profession::Farmer)
}

/// The crop cells with work for the farmer, at most `reach.0` cells sideways
/// and `reach.1` up or down from the cell `centre`.
fn chores(
  w: &World,
  villager: &Villager,
  centre: BlockPos,
  reach: (i32, i32),
) -> Vec<(BlockPos, FieldWork)> {
  let c = w.content();
  let crop = villager.plantable(c).map(|(_, crop)| crop);
  let meal = villager.count_of(ItemKind::BoneMeal, c) > 0;
  let (side, up) = reach;
  let mut found = Vec::new();
  for dy in -up..=up {
    for dz in -side..=side {
      for dx in -side..=side {
        let cell = centre.add(dx, dy, dz);
        if let Some(work) = work_at(w, cell, crop, meal) {
          found.push((cell, work));
        }
      }
    }
  }
  found
}

/// The work at the cell `cell` over farmland, for a farmer that could plant
/// `crop` and has bone `meal` or not (villager document, 8.2). With the rule
/// `mob_griefing` off nothing is harvested (8.1).
///
/// APPROX: that rule stops neither the planting nor the bone meal, since the
/// document names only picking up and harvesting.
fn work_at(
  w: &World,
  cell: BlockPos,
  crop: Option<BlockKind>,
  meal: bool,
) -> Option<FieldWork> {
  // Above the top layer the world reads as air, where nothing can stand.
  if !w.dimension.heights.contains_y(cell.y) {
    return None;
  }
  let blocks = &w.content().blocks;
  let ground = blocks.kind_of(w.block(cell.add(0, -1, 0))?);
  if ground != BlockKind::Farmland {
    return None;
  }
  let s = w.block(cell)?;
  match blocks.kind_of(s) {
    BlockKind::Air => {
      let young = blocks.default_state(crop?);
      w.can_survive(young, cell).then_some(FieldWork::Plant)
    }
    BlockKind::Crop(kind) => {
      let age = blocks
        .value(s, PropertyKey::Age)
        .expect("a crop has an age");
      if age >= kind.max_age() {
        w.rules.mob_griefing.then_some(FieldWork::Harvest)
      } else {
        meal.then_some(FieldWork::Nourish)
      }
    }
    _ => None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::entity_store::village_day::tests::{
    field, live, mob, put, scene, set, settler, state,
  };
  use crate::villager::tests::cleric_trades;
  use haiku_content::{
    Content, CropKind, FoodKind, PlaceKind, TradeSwitches, VillagerType,
  };
  use haiku_core::Rng;
  use haiku_items::TradeList;

  /// Wheat seeds.
  const SEEDS: ItemKind = ItemKind::Seeds(SeedKind::Wheat);

  /// Wheat as a crop.
  const WHEAT: BlockKind = BlockKind::Crop(CropKind::Wheat);

  /// The cell of the crop beside the farmer of the tests.
  const CROP: BlockPos = BlockPos::new(9, 64, 8);

  /// The trades of a new Novice farmer of the plains.
  pub(crate) fn farmer_trades() -> TradeList {
    TradeList::new(
      Profession::Farmer,
      VillagerType::Plains,
      TradeSwitches::default(),
      Content::get(),
      &mut Rng::new(2),
    )
  }

  /// Makes the ground under `cell` farmland and sets wheat of the age `age`
  /// on it, or nothing.
  fn sow(w: &mut World, cell: BlockPos, age: Option<u8>) {
    put(w, cell.add(0, -1, 0), BlockKind::Farmland);
    if let Some(age) = age {
      let blocks = &Content::get().blocks;
      let wheat = blocks.default_state(WHEAT);
      set(w, cell, blocks.with_value(wheat, PropertyKey::Age, age));
    }
  }

  /// The age of the wheat at `cell`, `None` when none stands there.
  fn age_at(w: &World, cell: BlockPos) -> Option<u8> {
    let blocks = &w.content().blocks;
    let s = w.block(cell).expect("loaded");
    (blocks.kind_of(s) == WHEAT)
      .then(|| blocks.value(s, PropertyKey::Age).expect("wheat has an age"))
  }

  /// The villager's state of `id` for writing.
  fn own(store: &mut EntityStore, id: EntityId) -> &mut Villager {
    mob(store, id).villager.as_mut().expect("a villager")
  }

  /// Puts `count` items of `kind` into the slot `slot` of `villager`.
  fn give(villager: &mut Villager, slot: usize, kind: ItemKind, count: u8) {
    let stack = ItemStack::of(kind, count, Content::get());
    *villager.pack.slot_mut(slot) = Some(stack);
  }

  /// A farmer at (8.5, 64, 8.5) on farmland with young wheat, and wheat of
  /// the age `age` or an empty cell at `CROP`.
  fn farmer(
    store: &mut EntityStore,
    world: &mut World,
    age: Option<u8>,
  ) -> EntityId {
    sow(world, BlockPos::new(8, 64, 8), Some(0));
    sow(world, CROP, age);
    let id = settler(store, world, 8.5, 8.5);
    own(store, id).set_trades(farmer_trades());
    id
  }

  /// The items of `kind` that `id` holds.
  fn held(store: &EntityStore, id: EntityId, kind: ItemKind) -> u32 {
    state(store, id).count_of(kind, Content::get())
  }

  #[test]
  fn r575_the_work_at_a_cell_follows_from_its_crop_and_the_pack() {
    // Villager document 8.1 and 8.2.
    let mut w = field();
    let at = BlockPos::new(5, 64, 5);
    let seed = Some(WHEAT);
    assert_eq!(work_at(&w, at, seed, true), None, "no farmland");
    sow(&mut w, at, None);
    assert_eq!(work_at(&w, at, seed, true), Some(FieldWork::Plant));
    assert_eq!(work_at(&w, at, None, true), None, "nothing to plant");
    sow(&mut w, at, Some(6));
    assert_eq!(work_at(&w, at, seed, true), Some(FieldWork::Nourish));
    assert_eq!(work_at(&w, at, seed, false), None, "no bone meal");
    sow(&mut w, at, Some(7));
    assert_eq!(work_at(&w, at, None, false), Some(FieldWork::Harvest));
    w.rules.mob_griefing = false;
    assert_eq!(work_at(&w, at, seed, true), None, "the rule is off");
    // A cell above the top layer reads as air.
    let top = w.dimension.heights;
    let above = (0..).find(|&y| !top.contains_y(y)).expect("a last layer");
    let over = BlockPos::new(5, above, 5);
    put(&mut w, over.add(0, -1, 0), BlockKind::Farmland);
    assert_eq!(work_at(&w, over, seed, true), None);
  }

  #[test]
  fn r575_farmland_counts_4_cells_sideways_and_2_up_or_down() {
    // Villager document 8.2.
    let mut w = field();
    let feet = BlockPos::new(8, 70, 8);
    let cells = [
      (feet.add(1, 0, 1), true, true),
      (feet.add(-1, 1, 0), true, true),
      (feet.add(2, 0, 0), true, false),
      (feet.add(4, 2, -4), true, false),
      (feet.add(-4, -2, 4), true, false),
      (feet.add(5, 0, 0), false, false),
      (feet.add(0, 3, 0), false, false),
    ];
    for (cell, _, _) in cells {
      sow(&mut w, cell, Some(7));
    }
    let villager = Villager::unsettled();
    for (reach, near) in [(FIELD, false), (ARM, true)] {
      let found = chores(&w, &villager, feet, reach);
      for (cell, seen, touched) in cells {
        let listed = found.contains(&(cell, FieldWork::Harvest));
        let want = if near { touched } else { seen };
        assert_eq!(listed, want, "{cell:?} within {reach:?}");
      }
    }
  }

  #[test]
  fn r575_a_farmer_harvests_ripe_wheat_and_plants_the_cell_again() {
    // Villager document 8.2, for a farmer that stands on farmland.
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let id = farmer(&mut store, &mut world, Some(7));
    give(own(&mut store, id), 0, SEEDS, 1);
    live(&mut store, &mut world, &mut player, &mut rng, 100);
    assert_eq!(age_at(&world, CROP), Some(0), "harvested and planted");
    assert_eq!(held(&store, id, ItemKind::Wheat), 1, "it took the wheat");
  }

  #[test]
  fn r575_without_the_rule_a_farmer_plants_but_does_not_harvest() {
    // Villager document 8.1. That planting goes on is APPROX.
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    world.rules.mob_griefing = false;
    let id = farmer(&mut store, &mut world, Some(7));
    let empty = BlockPos::new(7, 64, 8);
    sow(&mut world, empty, None);
    give(own(&mut store, id), 0, SEEDS, 2);
    live(&mut store, &mut world, &mut player, &mut rng, 100);
    assert_eq!(age_at(&world, CROP), Some(7));
    assert_eq!(age_at(&world, empty), Some(0));
    assert_eq!(held(&store, id, SEEDS), 1);
  }

  #[test]
  fn r575_only_a_farmer_farms_and_only_during_work() {
    // Villager document 8.2.
    for (time, farms) in [(100, true), (2_500, false)] {
      let (mut world, mut player, mut store) = scene(time);
      let mut rng = Rng::new(5);
      let id = farmer(&mut store, &mut world, Some(7));
      if !farms {
        let mut cleric = Villager::unsettled();
        cleric.set_trades(cleric_trades());
        mob(&mut store, id).villager = Some(Box::new(cleric));
      }
      live(&mut store, &mut world, &mut player, &mut rng, 200);
      assert_eq!(age_at(&world, CROP), Some(7), "from tick {time}");
    }
  }

  #[test]
  fn r575_a_farmer_uses_bone_meal_on_a_young_crop() {
    // Villager document 8.2; one bone meal is 2 to 5 stages (L1690).
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 8.5, 8.5);
    own(&mut store, id).set_trades(farmer_trades());
    sow(&mut world, CROP, Some(0));
    give(own(&mut store, id), 3, ItemKind::BoneMeal, 1);
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    let age = age_at(&world, CROP).expect("the wheat stands");
    assert!((2..=5).contains(&age), "age {age}");
    assert_eq!(held(&store, id, ItemKind::BoneMeal), 0);
  }

  #[test]
  fn r575_a_farmer_walks_to_a_field_within_its_sight() {
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let far = BlockPos::new(12, 64, 8);
    sow(&mut world, far, Some(7));
    let id = settler(&mut store, &world, 8.5, 8.5);
    own(&mut store, id).set_trades(farmer_trades());
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    // It may have planted the cell again with a seed of the harvest.
    assert_ne!(age_at(&world, far), Some(7), "it is harvested");
  }

  #[test]
  fn r575_at_the_composter_seeds_become_bone_meal_and_wheat_bread() {
    // Villager document 8.2: 3 wheat for a bread, and 10 seeds of each kind
    // are kept.
    let c = Content::get();
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let composter = c.blocks.default_state(BlockKind::Composter);
    let six = c.blocks.with_value(composter, PropertyKey::Level, 6);
    set(&mut world, CROP, six);
    let mut villager = Villager::unsettled();
    let beets = ItemKind::Seeds(SeedKind::Beetroot);
    give(&mut villager, 0, SEEDS, 40);
    give(&mut villager, 1, beets, 20);
    give(&mut villager, 2, ItemKind::Wheat, 7);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    store.use_composter(&mut villager, CROP, feet, &mut ctx);
    assert!(villager.count_of(SEEDS, c) >= 30, "at most 10 in one use");
    let bread = ItemKind::Food(FoodKind::Bread);
    assert_eq!(villager.count_of(bread, c), 2);
    assert_eq!(villager.count_of(ItemKind::Wheat, c), 1);
    for _ in 0..12 {
      store.use_composter(&mut villager, CROP, feet, &mut ctx);
    }
    assert_eq!(villager.count_of(SEEDS, c), 10);
    assert_eq!(villager.count_of(beets, c), 10);
    let meal = villager.count_of(ItemKind::BoneMeal, c);
    // The first rise fills it, and each 7 more fill it again.
    assert!((1..=6).contains(&meal), "{meal} bone meal of 40 seeds");
    assert!(villager.day.unsaved);
  }

  #[test]
  fn r575_a_farmer_tends_its_field_and_bakes_at_its_composter() {
    // The whole of villager document 8.2 in one work period.
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let site = BlockPos::new(10, 64, 7);
    put(&mut world, site, BlockKind::Composter);
    let mut cells = Vec::new();
    for x in 6..=8 {
      for z in 6..=8 {
        let cell = BlockPos::new(x, 64, z);
        sow(&mut world, cell, Some(7));
        cells.push(cell);
      }
    }
    let id = settler(&mut store, &world, 9.5, 9.5);
    assert!(store.claims.take(site, 1, id));
    let villager = own(&mut store, id);
    villager.places.site = Some(site);
    villager.set_trades(farmer_trades());
    give(villager, 0, SEEDS, 9);
    live(&mut store, &mut world, &mut player, &mut rng, 5_000);
    for cell in cells {
      let age = age_at(&world, cell).expect("it is planted again");
      assert!(age < 7, "{cell:?} was not harvested");
    }
    let bread = held(&store, id, ItemKind::Food(FoodKind::Bread));
    let wheat = held(&store, id, ItemKind::Wheat);
    assert!(bread >= 1 && wheat < 3, "{bread} bread, {wheat} wheat");
    let kept = state(&store, id).places().site;
    assert_eq!(kept, Some(site));
    let job_site = PlaceKind::JobSite(Profession::Farmer);
    assert_eq!(world.place_at(site), Some(job_site));
  }
}
