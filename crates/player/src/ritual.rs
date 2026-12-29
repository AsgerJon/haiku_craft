//! The ritual of the pedestals (design 6.2, 6.3; R533): when it starts,
//! what it locks, how it ends, and what a renderer reads of it.
//!
//! The clock of a ritual lives in the keystone pedestal's block entity
//! (`Pedestal::ritual_left`), so it is saved with the chunk and survives
//! a save and reload in the middle. The session counts it down once per
//! tick, only for a keystone whose chunk ticks. Whether the twelve
//! ordinary pedestals are locked is read from that clock, never stored on
//! them, so no lock can be left behind.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, ItemKind};
use haiku_core::{BlockPos, DimensionType};
use haiku_items::{
  check_figure, keystone_candidates, figure_cells, BlockEntities,
  BlockEntity, CompassTarget, ItemStack, PedestalKind,
};
use haiku_world::World;

use crate::RitualStep;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The half width of the figure's square (design 6.2).
const HALF: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The kind of the block at `p`, or `None` for a cell in an unloaded
/// chunk.
fn block_kind(world: &World, p: BlockPos) -> Option<BlockKind> {
  world
    .block(p)
    .map(|state| world.content().blocks.kind_of(state))
}

/// The pedestal kind of the block at `p`, or `None` for another block or
/// a cell in an unloaded chunk.
pub fn pedestal_kind_at(world: &World, p: BlockPos) -> Option<PedestalKind> {
  block_kind(world, p).and_then(PedestalKind::of_block)
}

/// The keystone cells a pedestal at `p` may belong to: itself for a
/// keystone, else the twelve cells it would be the edge of.
fn keystones_around(world: &World, p: BlockPos) -> Vec<BlockPos> {
  match pedestal_kind_at(world, p) {
    Some(PedestalKind::Keystone) => vec![p],
    Some(PedestalKind::Ordinary) => keystone_candidates(p).to_vec(),
    None => Vec::new(),
  }
}

/// The keystone of a running ritual that the pedestal at `p` belongs to,
/// if one runs. While it runs nothing can be taken from or set on the
/// thirteen pedestals (design 6.3).
pub fn ritual_near(
  world: &World,
  blocks: &BlockEntities,
  p: BlockPos,
) -> Option<BlockPos> {
  keystones_around(world, p).into_iter().find(|&k| {
    pedestal_kind_at(world, k) == Some(PedestalKind::Keystone)
      && matches!(
        blocks.get(k),
        Some(BlockEntity::Pedestal(e)) if e.is_running()
      )
  })
}

/// The progress of the running ritual the pedestal at `p` belongs to,
/// from 0 to 1, and 0 when none runs. A renderer reads it for each of
/// the thirteen pedestals (R533).
pub fn ritual_progress_at(
  world: &World,
  blocks: &BlockEntities,
  p: BlockPos,
) -> f32 {
  match ritual_near(world, blocks, p) {
    Some(k) => match blocks.get(k) {
      Some(BlockEntity::Pedestal(e)) => e.ritual_progress(),
      _ => 0.0,
    },
    None => 0.0,
  }
}

/// The item a pedestal shows, for a renderer: `None` for an empty one or
/// one with no entity yet (R533).
pub fn pedestal_item(
  blocks: &BlockEntities,
  p: BlockPos,
) -> Option<&ItemStack> {
  match blocks.get(p) {
    Some(BlockEntity::Pedestal(e)) => e.item(),
    _ => None,
  }
}

/// Whether the pedestal at `p` holds an Eye of Ender.
fn holds_eye(c: &Content, blocks: &BlockEntities, p: BlockPos) -> bool {
  matches!(
    blocks.get(p),
    Some(BlockEntity::Pedestal(e)) if e.holds_eye(c)
  )
}

/// The twelve cells around the keystone at `keystone` when a ritual could
/// start there with an eye on each of them: the figure is valid, and the
/// keystone is empty and idle (design 6.3). `None` when one of these fails,
/// and out of the Overworld (see `start_ritual_after_set`).
fn waiting_ring(
  world: &World,
  blocks: &BlockEntities,
  keystone: BlockPos,
) -> Option<[BlockPos; 12]> {
  let kind_at = |p: BlockPos| pedestal_kind_at(world, p);
  let idle_and_empty = match blocks.get(keystone) {
    None => true,
    Some(BlockEntity::Pedestal(e)) => {
      e.item().is_none() && !e.is_running()
    }
    Some(_) => false,
  };
  if world.dimension != DimensionType::OVERWORLD
    || kind_at(keystone) != Some(PedestalKind::Keystone)
    || !idle_and_empty
  {
    return None;
  }
  check_figure(keystone, &kind_at).ok()
}

/// How many of the other pedestals hold an eye in the figure that the
/// pedestal at `p` belongs to, 0 to 11 (R610). It is 0 where no ritual can
/// start (`waiting_ring`), and on a keystone that holds an item. Between
/// two figures the fuller one counts.
pub(crate) fn eyes_beside(
  world: &World,
  blocks: &BlockEntities,
  p: BlockPos,
) -> usize {
  let c = world.content();
  keystones_around(world, p)
    .into_iter()
    .filter_map(|keystone| waiting_ring(world, blocks, keystone))
    .map(|ring| {
      ring
        .iter()
        .filter(|&&q| q != p && holds_eye(c, blocks, q))
        .count()
    })
    .max()
    .unwrap_or(0)
}

/// Starts the ritual when the figure around the pedestal at `set_at` is
/// valid, an eye lies on each of the twelve, and the keystone is empty
/// (design 6.3). Call it after an eye was set. Returns true when a ritual
/// started.
///
/// APPROX: the design does not speak of other dimensions; the ritual
/// runs in the Overworld only, and elsewhere the eyes simply stay on
/// display.
pub fn start_ritual_after_set(
  world: &World,
  blocks: &mut BlockEntities,
  set_at: BlockPos,
) -> bool {
  let c = world.content();
  for keystone in keystones_around(world, set_at) {
    let Some(ring) = waiting_ring(world, blocks, keystone) else {
      continue;
    };
    if !ring.iter().all(|&p| holds_eye(c, blocks, p)) {
      continue;
    }
    if blocks.get(keystone).is_none() {
      blocks.insert(keystone, BlockEntity::Pedestal(Box::default()));
    }
    let Some(BlockEntity::Pedestal(e)) = blocks.get_mut(keystone) else {
      panic!("the keystone at {keystone:?} holds a pedestal entity");
    };
    e.start_ritual();
    return true;
  }
  false
}

/// Every position whose block entity is a pedestal with a running ritual.
pub fn running_keystones(blocks: &BlockEntities) -> Vec<BlockPos> {
  blocks.positions_where(
    |e| matches!(e, BlockEntity::Pedestal(p) if p.is_running()),
  )
}

/// Counts the ritual of the keystone at `keystone` down one tick, after
/// checking that the figure still stands (design 6.3; R533).
///
/// A part of the figure in an unloaded chunk pauses the clock. A figure
/// that is no longer valid with an eye on each of the twelve, or a
/// keystone block that is gone, ends the ritual with nothing made. When
/// this tick is the last the result is `Done`, and the caller calls
/// `complete_ritual`.
///
/// # Panics
///
/// When `keystone` has no running pedestal entity.
pub fn advance_ritual(
  world: &World,
  blocks: &mut BlockEntities,
  keystone: BlockPos,
) -> RitualStep {
  match blocks.get(keystone) {
    Some(BlockEntity::Pedestal(e)) if e.is_running() => {}
    other => panic!("no ritual runs at {keystone:?}: {other:?}"),
  }
  let c = world.content();
  for dz in -HALF..=HALF {
    for dx in -HALF..=HALF {
      let cell = BlockPos::new(keystone.x + dx, keystone.y, keystone.z + dz);
      if block_kind(world, cell).is_none() {
        return RitualStep::Paused;
      }
    }
  }
  let kind_at = |p: BlockPos| pedestal_kind_at(world, p);
  let standing = world.dimension == DimensionType::OVERWORLD
    && kind_at(keystone) == Some(PedestalKind::Keystone)
    && check_figure(keystone, &kind_at)
      .is_ok_and(|ring| ring.iter().all(|&p| holds_eye(c, blocks, p)));
  let Some(BlockEntity::Pedestal(e)) = blocks.get_mut(keystone) else {
    panic!("the keystone entity was read above");
  };
  if !standing {
    e.cancel_ritual();
    return RitualStep::Cancelled;
  }
  if e.advance_ritual() {
    RitualStep::Done
  } else {
    RitualStep::Running
  }
}

/// Ends a ritual that reached `Done`: the twelve eyes are gone and one
/// Ender Compass bound to `target` lies on the keystone pedestal, to be
/// taken by hand. The thirteen pedestals remain (design 6.3, 6.4).
///
/// # Panics
///
/// When the keystone or an edge pedestal has no pedestal entity, an edge
/// pedestal holds no eye, or the keystone holds an item.
pub fn complete_ritual(
  blocks: &mut BlockEntities,
  keystone: BlockPos,
  target: CompassTarget,
  c: &Content,
) {
  for cell in figure_cells(keystone) {
    let Some(BlockEntity::Pedestal(e)) = blocks.get_mut(cell) else {
      panic!("no pedestal entity at {cell:?} to give its eye");
    };
    assert!(e.holds_eye(c), "the pedestal at {cell:?} holds no eye");
    e.take();
  }
  let Some(BlockEntity::Pedestal(e)) = blocks.get_mut(keystone) else {
    panic!("no pedestal entity at {keystone:?} to hold the compass");
  };
  assert!(e.ritual_left() == 0, "the ritual at {keystone:?} still runs");
  let compass = ItemStack::of(ItemKind::EnderCompass, 1, c)
    .with_compass(target, c);
  e.set(compass);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::body::Body;
  use crate::body_params::BodyParams;
  use crate::interaction::{use_on_block, Interaction};
  use crate::player_event::PlayerEvent;
  use crate::player_tick_context::PlayerTickContext;
  use haiku_content::{BlockKind, BlockStateId};
  use haiku_core::{
    BlockPos, ChunkPos, DimensionHeights, DimensionId, Direction, Rng, Vec3,
  };
  use haiku_items::{
    figure_cells, CompassReading, Hand, PlayerInventory, RITUAL_TICKS,
  };
  use haiku_world::{BlockHit, Chunk, SetBlockFlags};

  /// The keystone of the test figure, inside chunk (0, 0).
  const KEY: BlockPos = BlockPos::new(8, 11, 8);

  /// The block of the twelve.
  const PEDESTAL: BlockKind = BlockKind::Pedestal;

  /// A change to the test figure that keeps a ritual from starting.
  type Spoil = fn(&mut World, &mut BlockEntities);

  fn c() -> &'static Content {
    Content::get()
  }

  /// A world of the Overworld with chunk (0, 0) loaded and the figure
  /// built: a keystone pedestal and twelve pedestals, no eyes.
  fn figure_world() -> World {
    let mut w = World::new(0, Rng::new(0), c());
    let chunk = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    w.insert_chunk(chunk);
    put(&mut w, KEY, BlockKind::KeystonePedestal);
    for cell in figure_cells(KEY) {
      put(&mut w, cell, BlockKind::Pedestal);
    }
    w
  }

  fn clear(w: &mut World, p: BlockPos) {
    w.set_block(p, BlockStateId::AIR, SetBlockFlags::RAW)
      .expect("the cell lies in the loaded chunk");
  }

  fn put(w: &mut World, p: BlockPos, kind: BlockKind) {
    let state = c().blocks.default_state(kind);
    w.set_block(p, state, SetBlockFlags::RAW)
      .expect("the cell lies in the loaded chunk");
  }

  /// A player's use of the main hand (holding `held`) on the pedestal at
  /// `p`. Returns whether the use took effect.
  fn use_with(
    w: &mut World,
    blocks: &mut BlockEntities,
    inv: &mut PlayerInventory,
    held: Option<ItemStack>,
    p: BlockPos,
    sneaking: bool,
  ) -> bool {
    use_hand(w, blocks, inv, (Hand::Main, held), p, sneaking).applied
  }

  /// A player's use of `hand`, which holds `held`, on the pedestal at `p`,
  /// with all that came of it.
  fn use_hand(
    w: &mut World,
    blocks: &mut BlockEntities,
    inv: &mut PlayerInventory,
    (hand, held): (Hand, Option<ItemStack>),
    p: BlockPos,
    sneaking: bool,
  ) -> Interaction {
    *inv.hand_mut(hand) = held;
    let feet = Vec3::new(2.5, 11.0, 2.5);
    let mut body = Body::new(feet, BodyParams::player());
    body.set_movement(false, sneaking);
    let hit = BlockHit {
      pos: p,
      face: Direction::Up,
      point: Vec3::new(f64::from(p.x) + 0.5, f64::from(p.y) + 1.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: w,
      block_entities: blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    use_on_block(hit, hand, inv, &mut ctx, &body, false, true)
  }

  /// The events of a use of the main hand on the pedestal at `p` without
  /// sneaking.
  fn told(
    w: &mut World,
    b: &mut BlockEntities,
    inv: &mut PlayerInventory,
    held: Option<ItemStack>,
    p: BlockPos,
  ) -> Vec<PlayerEvent> {
    use_hand(w, b, inv, (Hand::Main, held), p, false).events
  }

  /// The event of an item set on the pedestal at `pos`.
  fn set_event(pos: BlockPos, eyes: Option<usize>) -> Vec<PlayerEvent> {
    vec![PlayerEvent::PedestalSet { pos, eyes }]
  }

  fn eye() -> ItemStack {
    ItemStack::of(ItemKind::EyeOfEnder, 1, c())
  }

  /// Sets an eye on the pedestal at `p` through the player's use.
  fn set_eye(
    w: &mut World,
    b: &mut BlockEntities,
    inv: &mut PlayerInventory,
    p: BlockPos,
  ) -> bool {
    use_with(w, b, inv, Some(eye()), p, false)
  }

  /// Takes the item of the pedestal at `p` with an empty hand.
  fn take_back(
    w: &mut World,
    b: &mut BlockEntities,
    inv: &mut PlayerInventory,
    p: BlockPos,
  ) -> Option<ItemStack> {
    let took = use_with(w, b, inv, None, p, false);
    let got = inv.take_all().pop();
    assert_eq!(took, got.is_some(), "{p:?}");
    got
  }

  fn item_at(b: &BlockEntities, p: BlockPos) -> Option<ItemStack> {
    pedestal_item(b, p).cloned()
  }

  fn target() -> CompassTarget {
    CompassTarget {
      door: BlockPos::new(300, 72, -40),
      dimension: DimensionId::Overworld,
    }
  }

  /// Sets eyes on all twelve ordinary pedestals of the figure.
  fn eye_all(
    w: &mut World,
    b: &mut BlockEntities,
    inv: &mut PlayerInventory,
  ) {
    for cell in figure_cells(KEY) {
      assert!(set_eye(w, b, inv, cell), "{cell:?}");
    }
  }

  fn running(b: &BlockEntities) -> bool {
    matches!(
      b.get(KEY),
      Some(BlockEntity::Pedestal(e)) if e.is_running()
    )
  }

  /// Runs the ritual to its end, as the session does: the number of
  /// ticks it took, 100 for a ritual that ends well.
  fn run_out(w: &World, b: &mut BlockEntities) -> (u16, RitualStep) {
    for tick in 1..=RITUAL_TICKS + 5 {
      match advance_ritual(w, b, KEY) {
        RitualStep::Running => {}
        other => return (tick, other),
      }
    }
    panic!("the ritual never ended");
  }

  #[test]
  fn r533_t1_a_valid_figure_with_12_eyes_gives_one_compass_after_100_ticks()
  {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    for (i, cell) in figure_cells(KEY).into_iter().enumerate() {
      assert!(!running(&b), "not before the twelfth eye ({i})");
      assert!(set_eye(&mut w, &mut b, &mut inv, cell));
    }
    assert!(running(&b), "the twelfth eye starts the ritual");
    let (ticks, step) = run_out(&w, &mut b);
    assert_eq!((ticks, step), (100, RitualStep::Done));
    complete_ritual(&mut b, KEY, target(), c());
    for cell in figure_cells(KEY) {
      assert_eq!(item_at(&b, cell), None, "the eye at {cell:?} is gone");
      assert_eq!(pedestal_kind_at(&w, cell), Some(PedestalKind::Ordinary));
    }
    let compass = item_at(&b, KEY).expect("the compass floats on the key");
    assert_eq!(compass.compass, Some(target()));
    assert_eq!(compass.def(c()).kind, ItemKind::EnderCompass);
    // It is taken by hand, bound.
    let got = take_back(&mut w, &mut b, &mut inv, KEY).expect("taken");
    assert_eq!(got.compass, Some(target()));
    assert_eq!(item_at(&b, KEY), None);
  }

  #[test]
  fn r533_t1_11_eyes_give_nothing_and_every_eye_comes_back() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    let cells = figure_cells(KEY);
    for &cell in &cells[..11] {
      assert!(set_eye(&mut w, &mut b, &mut inv, cell));
    }
    assert!(!running(&b));
    for &cell in &cells[..11] {
      assert_eq!(take_back(&mut w, &mut b, &mut inv, cell), Some(eye()));
    }
  }

  /// Sets 12 eyes on a changed figure and checks that nothing starts and
  /// that every eye can be taken back.
  fn invalid_figure_gives_nothing(
    change: impl Fn(&mut World) -> Vec<BlockPos>,
  ) {
    let mut w = figure_world();
    let edge = change(&mut w);
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    for &cell in &edge {
      assert!(set_eye(&mut w, &mut b, &mut inv, cell), "{cell:?}");
    }
    assert!(!running(&b), "an invalid figure starts nothing");
    for &cell in &edge {
      assert_eq!(take_back(&mut w, &mut b, &mut inv, cell), Some(eye()));
    }
  }

  #[test]
  fn r533_t1_a_pedestal_in_a_corner_gives_nothing() {
    invalid_figure_gives_nothing(|w| {
      let corner = BlockPos::new(KEY.x + 2, KEY.y, KEY.z + 2);
      put(w, corner, BlockKind::Pedestal);
      figure_cells(KEY).to_vec()
    });
  }

  #[test]
  fn r533_t1_one_pedestal_a_cell_higher_gives_nothing() {
    invalid_figure_gives_nothing(|w| {
      let mut cells = figure_cells(KEY).to_vec();
      let old = cells[3];
      clear(w, old);
      let up = BlockPos::new(old.x, old.y + 1, old.z);
      put(w, up, BlockKind::Pedestal);
      cells[3] = up;
      cells
    });
  }

  #[test]
  fn r533_an_extra_pedestal_on_an_inner_cell_gives_nothing() {
    invalid_figure_gives_nothing(|w| {
      put(w, BlockPos::new(KEY.x + 1, KEY.y, KEY.z), BlockKind::Pedestal);
      figure_cells(KEY).to_vec()
    });
  }

  #[test]
  fn r533_nothing_can_be_taken_or_set_while_the_ritual_runs() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    eye_all(&mut w, &mut b, &mut inv);
    assert!(running(&b));
    let cells = figure_cells(KEY);
    for _ in 0..10 {
      assert_eq!(advance_ritual(&w, &mut b, KEY), RitualStep::Running);
    }
    // Taking: the use is absorbed and the eye stays.
    for p in cells.into_iter().chain([KEY]) {
      assert!(use_with(&mut w, &mut b, &mut inv, None, p, false), "{p:?}");
      assert!(inv.take_all().is_empty(), "nothing was handed over");
    }
    for cell in cells {
      assert_eq!(item_at(&b, cell), Some(eye()), "{cell:?}");
    }
    // Setting on the keystone is refused.
    let stick = ItemStack::of(ItemKind::Stick, 1, c());
    assert!(use_with(&mut w, &mut b, &mut inv, Some(stick), KEY, false));
    assert_eq!(item_at(&b, KEY), None);
    let (left, step) = run_out(&w, &mut b);
    assert_eq!((left, step), (90, RitualStep::Done));
  }

  #[test]
  fn r533_breaking_a_pedestal_ends_the_ritual_and_the_eyes_stay() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    eye_all(&mut w, &mut b, &mut inv);
    for _ in 0..20 {
      assert_eq!(advance_ritual(&w, &mut b, KEY), RitualStep::Running);
    }
    let cells = figure_cells(KEY);
    clear(&mut w, cells[5]);
    b.remove(cells[5]);
    assert_eq!(advance_ritual(&w, &mut b, KEY), RitualStep::Cancelled);
    assert!(!running(&b), "the clock is cleared");
    assert_eq!(item_at(&b, KEY), None, "nothing was made");
    for (i, cell) in cells.into_iter().enumerate() {
      if i != 5 {
        assert_eq!(item_at(&b, cell), Some(eye()), "{cell:?}");
        assert_eq!(take_back(&mut w, &mut b, &mut inv, cell), Some(eye()));
      }
    }
  }

  #[test]
  fn r533_a_second_ritual_works_on_the_same_pedestals() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    eye_all(&mut w, &mut b, &mut inv);
    assert_eq!(run_out(&w, &mut b).1, RitualStep::Done);
    complete_ritual(&mut b, KEY, target(), c());
    // The compass still lies on the keystone: a second ritual waits.
    eye_all(&mut w, &mut b, &mut inv);
    assert!(!running(&b), "the keystone is not empty");
    take_back(&mut w, &mut b, &mut inv, KEY).expect("the compass");
    for cell in figure_cells(KEY) {
      take_back(&mut w, &mut b, &mut inv, cell).expect("an eye");
    }
    eye_all(&mut w, &mut b, &mut inv);
    assert!(running(&b), "the figure works again");
    assert_eq!(run_out(&w, &mut b), (100, RitualStep::Done));
    complete_ritual(&mut b, KEY, target(), c());
    assert!(item_at(&b, KEY).is_some());
  }

  #[test]
  fn r533_a_figure_in_the_nether_keeps_its_eyes_on_display() {
    let mut w = World::new_in(
      DimensionId::Nether.dimension_type(),
      0,
      Rng::new(0),
      c(),
    );
    let chunk = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::NETHER);
    w.insert_chunk(chunk);
    put(&mut w, KEY, BlockKind::KeystonePedestal);
    for cell in figure_cells(KEY) {
      put(&mut w, cell, BlockKind::Pedestal);
    }
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    eye_all(&mut w, &mut b, &mut inv);
    assert!(!running(&b));
    for cell in figure_cells(KEY) {
      assert_eq!(item_at(&b, cell), Some(eye()));
    }
  }

  #[test]
  fn r533_the_progress_reads_from_every_pedestal_of_the_figure() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    assert_eq!(ritual_progress_at(&w, &b, KEY), 0.0);
    eye_all(&mut w, &mut b, &mut inv);
    for _ in 0..50 {
      advance_ritual(&w, &mut b, KEY);
    }
    for p in figure_cells(KEY).into_iter().chain([KEY]) {
      let progress = ritual_progress_at(&w, &b, p);
      assert!((progress - 0.5).abs() < 1e-6, "{p:?}: {progress}");
    }
    assert_eq!(running_keystones(&b), vec![KEY]);
  }

  #[test]
  fn r533_a_pedestal_in_an_unloaded_chunk_pauses_the_clock() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    eye_all(&mut w, &mut b, &mut inv);
    assert_eq!(advance_ritual(&w, &mut b, KEY), RitualStep::Running);
    // A keystone at the edge of the chunk: its square reaches chunk 1.
    let mut edge = World::new(0, Rng::new(0), c());
    edge.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    let mut eb = BlockEntities::new();
    let key = BlockPos::new(15, 11, 8);
    put(&mut edge, key, BlockKind::KeystonePedestal);
    let mut e = haiku_items::Pedestal::new();
    e.start_ritual();
    eb.insert(key, BlockEntity::Pedestal(Box::new(e)));
    assert_eq!(advance_ritual(&edge, &mut eb, key), RitualStep::Paused);
    match eb.get(key) {
      Some(BlockEntity::Pedestal(e)) => {
        assert_eq!(e.ritual_left(), RITUAL_TICKS, "the clock stood still");
      }
      _ => panic!("the keystone entity"),
    }
  }

  #[test]
  fn r533_a_sneaking_player_places_a_block_against_a_pedestal() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    let ped = ItemStack::of(ItemKind::Block(BlockKind::Pedestal), 1, c());
    let cell = figure_cells(KEY)[0];
    let sneak =
      use_with(&mut w, &mut b, &mut inv, Some(ped.clone()), cell, true);
    // The held block is placed on top of the pedestal and not set on it.
    assert!(sneak, "the block was placed");
    assert_eq!(item_at(&b, cell), None);
    let above = BlockPos::new(cell.x, cell.y + 1, cell.z);
    assert_eq!(block_kind(&w, above), Some(BlockKind::Pedestal));
    assert!(inv.hand(Hand::Main).is_none(), "the block was used up");
    let plain = use_with(&mut w, &mut b, &mut inv, Some(ped), cell, false);
    assert!(plain, "an item is set on it without sneaking");
    assert!(item_at(&b, cell).is_some());
  }

  #[test]
  fn r610_each_eye_on_the_ring_tells_how_many_lay_there_before() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    let cells = figure_cells(KEY);
    for (n, cell) in cells.into_iter().enumerate() {
      let events = told(&mut w, &mut b, &mut inv, Some(eye()), cell);
      assert_eq!(events, set_event(cell, Some(n)), "{cell:?}");
      // Taken back and set again it is the same eye, not one more.
      if n < 11 {
        let events = told(&mut w, &mut b, &mut inv, None, cell);
        assert_eq!(events, [PlayerEvent::PedestalTaken { pos: cell }]);
        inv.take_all();
        let events = told(&mut w, &mut b, &mut inv, Some(eye()), cell);
        assert_eq!(events, set_event(cell, Some(n)), "{cell:?} again");
      }
    }
    assert!(running(&b), "the twelfth has started the ritual");
  }

  #[test]
  fn r610_where_no_ritual_can_start_every_eye_counts_as_the_first() {
    const CORNER: BlockPos = BlockPos::new(KEY.x + 2, KEY.y, KEY.z + 2);
    let spoil: [(&str, Spoil); 3] = [
      ("no keystone", |w, _| clear(w, KEY)),
      ("a pedestal in a corner", |w, _| put(w, CORNER, PEDESTAL)),
      ("an item on the keystone", |_, b| {
        let mut full = haiku_items::Pedestal::new();
        full.set(ItemStack::of(ItemKind::Stick, 1, c()));
        b.insert(KEY, BlockEntity::Pedestal(Box::new(full)));
      }),
    ];
    for (why, change) in spoil {
      let mut w = figure_world();
      let mut b = BlockEntities::new();
      let mut inv = PlayerInventory::new();
      change(&mut w, &mut b);
      for cell in figure_cells(KEY) {
        let events = told(&mut w, &mut b, &mut inv, Some(eye()), cell);
        assert_eq!(events, set_event(cell, Some(0)), "{why}: {cell:?}");
      }
    }
    // An eye in the corner belongs to no figure, and one on the keystone
    // itself stands in the way of the eleven around it.
    let mut w = figure_world();
    put(&mut w, CORNER, PEDESTAL);
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    let events = told(&mut w, &mut b, &mut inv, Some(eye()), CORNER);
    assert_eq!(events, set_event(CORNER, Some(0)));
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    for cell in figure_cells(KEY).into_iter().skip(1) {
      assert!(set_eye(&mut w, &mut b, &mut inv, cell));
    }
    let events = told(&mut w, &mut b, &mut inv, Some(eye()), KEY);
    assert_eq!(events, set_event(KEY, Some(0)));
  }

  #[test]
  fn r610_either_hand_is_told_and_a_use_that_moves_nothing_is_not() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    let stick = || Some(ItemStack::of(ItemKind::Stick, 1, c()));
    let cells = figure_cells(KEY);
    let events = told(&mut w, &mut b, &mut inv, stick(), cells[0]);
    assert_eq!(events, set_event(cells[0], None), "no eye");
    // The pedestal is full, so the use is taken and changes nothing.
    let full = told(&mut w, &mut b, &mut inv, stick(), cells[0]);
    assert!(full.is_empty(), "{full:?}");
    inv.take_all();
    let used = use_hand(
      &mut w,
      &mut b,
      &mut inv,
      (Hand::Off, Some(eye())),
      cells[1],
      false,
    );
    assert_eq!(used.events, set_event(cells[1], Some(0)), "the off hand");
    assert!(used.applied);
    assert_eq!(item_at(&b, cells[1]), Some(eye()));
  }

  #[test]
  fn r610_a_locked_pedestal_tells_nothing() {
    let mut w = figure_world();
    let mut b = BlockEntities::new();
    let mut inv = PlayerInventory::new();
    eye_all(&mut w, &mut b, &mut inv);
    assert!(running(&b));
    for p in figure_cells(KEY).into_iter().chain([KEY]) {
      for held in [None, Some(eye())] {
        let events = told(&mut w, &mut b, &mut inv, held, p);
        assert!(events.is_empty(), "{p:?}: {events:?}");
        inv.take_all();
      }
    }
  }

  #[test]
  fn r533_the_compass_points_to_the_door_and_is_a_reading_of_its_holder() {
    let t = target();
    let at = Vec3::new(0.5, 70.0, 0.5);
    let r = CompassReading::of(Some(&t), DimensionId::Overworld, at, 0.0);
    assert!(matches!(r, CompassReading::Bearing { .. }));
    let near = Vec3::new(305.0, 70.0, -35.0);
    let r = CompassReading::of(Some(&t), DimensionId::Overworld, near, 0.0);
    assert_eq!(r, CompassReading::Arrived);
    let r = CompassReading::of(Some(&t), DimensionId::Nether, at, 0.0);
    assert_eq!(r, CompassReading::Spinning);
  }
}
