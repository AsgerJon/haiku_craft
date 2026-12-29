//! Pistons (Spec 5.9 (L2252 to L2270), 4.1.4 (L1471 to L1480); R309).
//!
//! A Piston or Sticky Piston extends when power reaches it from any side but
//! its front, or from the cell above it (the quasi-connection, L2256, which
//! is inferred). Its head then stands in the cell in front of it. The push
//! moves the line of blocks in front of the piston one cell along its
//! facing. A line of more than `PUSH_LIMIT` blocks does not move (L2257),
//! and an immovable block stops the push (L2265). A block that the push pops
//! is destroyed and drops its items (L2266, L1471). A Sticky Piston pulls
//! the block in front of its head back when it retracts. Slime Blocks and
//! Honey Blocks drag the blocks beside them along, but not each other
//! (L2268).
//!
//! APPROX: a move waits `MOVE_TICKS` (2) ticks, the spec's motion time
//! (L2258), and then happens at once. No Moving Piston cell is drawn during
//! the wait, so the blocks jump (gap, R309). The front of a piston gives it
//! no power, as in the standard game (inferred). The entity push (L2258) and
//! the sounds (L2259) are gaps.
//!
//! The head is a block of its own, `PistonHead`. It goes when the extended
//! base in front of it goes back (`update_head`).
//!
//! The quasi-connection reads the cell above the piston, so a change beside
//! that cell wakes the piston below it (`queue_near`), as the triggered
//! blocks are woken (R307).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::piston_cell::Cell;
use crate::{redstone, World};
use haiku_content::{BlockKind, BlockStateId, PropertyKey, StateFlags};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most blocks one push or pull moves (L2257; R309).
pub(crate) const PUSH_LIMIT: usize = 12;

/// Ticks from a change of power to the move it causes: the 2 tick motion
/// of the spec (L2258; R309). The move itself is instant (APPROX), at the
/// end of the wait, so a push that cuts its own power cannot run on in one
/// cascade.
pub(crate) const MOVE_TICKS: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The facing of the piston or head in state `s`.
fn facing_of(w: &World, s: BlockStateId) -> Direction {
  Direction::ALL[usize::from(w.value(s, PropertyKey::Facing))]
}

/// Whether `pos` holds the head of a piston that faces `facing` (R309).
fn is_head_at(w: &World, pos: BlockPos, facing: Direction) -> bool {
  w.block(pos).is_some_and(|s| {
    w.kind_of(s) == BlockKind::PistonHead && facing_of(w, s) == facing
  })
}

/// Whether a piston at `pos` facing `facing` is powered (Spec 5.9.1, L2256;
/// R309). Power from any side but the front counts, and so does power that
/// reaches the cell above, from any neighbour of that cell but the piston.
fn is_powered(w: &World, pos: BlockPos, facing: Direction) -> bool {
  let direct = Direction::ALL.iter().any(|&d| {
    d != facing && redstone::power_from(w, pos, pos.offset(d)) > 0
  });
  if direct {
    return true;
  }
  let above = pos.offset(Direction::Up);
  Direction::ALL.iter().any(|&d| {
    d != Direction::Down
      && redstone::power_from(w, above, above.offset(d)) > 0
  })
}

/// Whether the block in state `s` is popped by a push: it breaks and drops
/// its items instead of moving (L2266, L1471). These are the washed-away
/// blocks of L1862, which the spec calls flimsy, and fire, fluids, and
/// redstone dust (APPROX, R309). A block of two parts pops too, since one
/// half cannot move alone (R572): the documents name the doors (L1475,
/// L2266), and a bed is taken as one of the "most non-full blocks" of
/// L1475 (APPROX). A banner pops as well (L1475, R652): it was pushed along
/// before, which would have left its layers behind.
fn pops(w: &World, s: BlockStateId) -> bool {
  let kind = w.kind_of(s);
  let blocks = &w.content().blocks;
  let two_part = blocks.value(s, PropertyKey::DoubleBlockHalf).is_some()
    || blocks.value(s, PropertyKey::BedPart).is_some();
  matches!(
    kind,
    BlockKind::Fire
      | BlockKind::Water
      | BlockKind::Lava
      | BlockKind::RedstoneWire
  ) || two_part
    || kind.is_banner()
    || blocks.info(s).flags.contains(StateFlags::WASHABLE)
}

/// What the cell `pos` is to a push or pull by the piston at `base` (Spec
/// 5.9.2; R309). A pull cannot move a push-only block, Glazed Terracotta
/// (L1477). A warded cell stops the move, also when it is empty (R602).
fn classify(
  w: &World,
  pos: BlockPos,
  base: BlockPos,
  pulling: bool,
) -> Cell {
  if pos == base {
    return Cell::Own;
  }
  if w.is_warded(pos) {
    return Cell::Stop;
  }
  let Some(s) = w.block(pos) else {
    return Cell::Stop;
  };
  if s == BlockStateId::AIR {
    return Cell::Empty;
  }
  if pops(w, s) {
    return Cell::Pop;
  }
  let kind = w.kind_of(s);
  if kind.is_piston() && w.value(s, PropertyKey::Extended) == 1 {
    return Cell::Stop;
  }
  let info = w.content().blocks.info(s);
  let hardness = w.content().blocks.def(info.block).hardness;
  let blocked = kind.is_piston_immovable()
    || hardness < 0.0
    || info.flags.contains(StateFlags::HAS_BLOCK_ENTITY);
  let push_only = pulling && matches!(kind, BlockKind::GlazedTerracotta(_));
  if blocked || push_only {
    return Cell::Stop;
  }
  Cell::Move
}

/// The sticky kind of the block at `pos`: a Slime Block or a Honey Block
/// (L1610, L2268; R309), or `None` for any other block.
fn sticky_kind(w: &World, pos: BlockPos) -> Option<BlockKind> {
  let kind = w.kind_at(pos)?;
  if matches!(kind, BlockKind::SlimeBlock | BlockKind::HoneyBlock) {
    Some(kind)
  } else {
    None
  }
}

/// Whether the block at `pos` is dragged by a sticky block of `kind`: any
/// block that is not sticky, or a sticky block of the same kind (L2268).
fn dragged_by(w: &World, kind: BlockKind, pos: BlockPos) -> bool {
  sticky_kind(w, pos).is_none_or(|k| k == kind)
}

/// Adds `pos` to `cells` unless it is there already.
fn add(cells: &mut Vec<BlockPos>, pos: BlockPos) {
  if !cells.contains(&pos) {
    cells.push(pos);
  }
}

/// The coordinate of `pos` along the unit step of `d`.
fn along(pos: BlockPos, d: Direction) -> i32 {
  let (dx, dy, dz) = d.offset();
  pos.x * dx + pos.y * dy + pos.z * dz
}

/// The cells that a push or pull along `mv` moves and pops, for the line
/// that starts at `start` (Spec 5.9.1, 5.9.2; R309). Each moved block must
/// have an empty, popped, or moved cell beyond it. Returns `None` when the
/// piston cannot move: an immovable block is in the way, more than
/// `PUSH_LIMIT` blocks would move, or the head or a block would leave the
/// layers of the world, where no block can exist (L70, R572).
fn gather(
  w: &World,
  base: BlockPos,
  start: BlockPos,
  mv: Direction,
  pulling: bool,
) -> Option<(Vec<BlockPos>, Vec<BlockPos>)> {
  let mut moved = Vec::new();
  let mut popped = Vec::new();
  // A cell above the top or below the bottom layer reads as air, so it is
  // tested here. `classify` does not test it: a sticky block beside such a
  // cell can still move sideways.
  if !w.is_loaded(start) {
    return None;
  }
  match classify(w, start, base, pulling) {
    Cell::Empty | Cell::Own => return Some((moved, popped)),
    Cell::Pop => {
      if !pulling {
        popped.push(start);
      }
      return Some((moved, popped));
    }
    Cell::Stop => return None,
    Cell::Move => moved.push(start),
  }
  let mut next = 0;
  while next < moved.len() {
    let c = moved[next];
    next += 1;
    let beyond = c.offset(mv);
    if !w.is_loaded(beyond) {
      return None;
    }
    match classify(w, beyond, base, pulling) {
      Cell::Empty => {}
      Cell::Pop => add(&mut popped, beyond),
      Cell::Move => add(&mut moved, beyond),
      Cell::Stop | Cell::Own => return None,
    }
    if let Some(kind) = sticky_kind(w, c) {
      for d in Direction::ALL {
        if d == mv {
          continue;
        }
        let n = c.offset(d);
        match classify(w, n, base, pulling) {
          Cell::Stop => return None,
          Cell::Move if dragged_by(w, kind, n) => add(&mut moved, n),
          _ => {}
        }
      }
    }
    if moved.len() > PUSH_LIMIT {
      return None;
    }
  }
  Some((moved, popped))
}

/// Moves the blocks of a plan one cell along `mv` and pops the others. Each
/// write is light work only; the caller queues the updates of the cells in
/// `changed` (R309). The farthest block goes first, so every cell is empty
/// when a block enters it.
fn apply(
  w: &mut World,
  moved: &[BlockPos],
  popped: &[BlockPos],
  mv: Direction,
  changed: &mut Vec<BlockPos>,
) {
  for &p in popped {
    w.pop_block(p);
    changed.push(p);
  }
  let mut order = moved.to_vec();
  order.sort_by_key(|&p| std::cmp::Reverse(along(p, mv)));
  for p in order {
    let s = w.block(p).expect("a moved block is in a loaded cell");
    let to = p.offset(mv);
    w.put_quiet(to, s);
    w.put_quiet(p, BlockStateId::AIR);
    changed.push(p);
    changed.push(to);
  }
}

/// Extends the piston at `base` facing `facing` (Spec 5.9.1; R309): the line
/// in front moves one cell, then the head takes the front cell and the base
/// reads extended. A push that cannot move does nothing.
fn extend(w: &mut World, base: BlockPos, facing: Direction, sticky: bool) {
  let front = base.offset(facing);
  let Some((moved, popped)) = gather(w, base, front, facing, false) else {
    return;
  };
  let mut changed = vec![base, front];
  apply(w, &moved, &popped, facing, &mut changed);
  let head = w.state_of(BlockKind::PistonHead);
  let head = w.with(head, PropertyKey::Facing, facing.index() as u8);
  let head = w.with(head, PropertyKey::PistonType, u8::from(sticky));
  w.put_quiet(front, head);
  let s = w.block(base).expect("the piston is in a loaded cell");
  let on = w.with(s, PropertyKey::Extended, 1);
  w.put_quiet(base, on);
  w.notify(&changed);
}

/// Retracts the extended piston at `base` (Spec 5.9.1; R309): the head goes,
/// and a Sticky Piston pulls the line in front of the head back into it.
fn retract(w: &mut World, base: BlockPos, facing: Direction, sticky: bool) {
  let front = base.offset(facing);
  let mut changed = vec![base];
  if is_head_at(w, front, facing) {
    w.put_quiet(front, BlockStateId::AIR);
    changed.push(front);
  }
  let s = w.block(base).expect("the piston is in a loaded cell");
  let off = w.with(s, PropertyKey::Extended, 0);
  w.put_quiet(base, off);
  if sticky && w.block(front) == Some(BlockStateId::AIR) {
    let pull = facing.opposite();
    let start = front.offset(facing);
    if let Some((moved, popped)) = gather(w, base, start, pull, true) {
      apply(w, &moved, &popped, pull, &mut changed);
    }
  }
  w.notify(&changed);
}

/// The facing of the piston at `pos` in state `s`, whether it is extended,
/// and whether it is powered (Spec 5.9.1; R309). An extended flag with no
/// head in front of the piston does not count as extended.
fn read_piston(
  w: &World,
  pos: BlockPos,
  s: BlockStateId,
) -> (Direction, bool, bool) {
  let facing = facing_of(w, s);
  let head = is_head_at(w, pos.offset(facing), facing);
  let extended = head && w.value(s, PropertyKey::Extended) == 1;
  (facing, extended, is_powered(w, pos, facing))
}

/// Settles the piston in state `s` at `pos` after a neighbour change (Spec
/// 5.9.1, L2258; R309). A piston whose power and extension disagree waits
/// `MOVE_TICKS` ticks, and then moves (`tick`). A piston that agrees cancels
/// its wait, and clears an extended flag that has no head behind it.
pub(crate) fn update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let (_, extended, powered) = read_piston(w, pos, s);
  let block = w.content().blocks.block_of(s);
  if powered != extended {
    w.schedule_tick(pos, block, MOVE_TICKS);
    return;
  }
  w.cancel_tick(pos, block);
  if (w.value(s, PropertyKey::Extended) == 1) != extended {
    let next = w.with(s, PropertyKey::Extended, u8::from(extended));
    w.put(pos, next);
  }
}

/// Runs the move of the piston at `pos` when its wait is up (Spec 5.9.1,
/// L2258; R309). The power is read again, so a piston whose power has gone
/// back does nothing. A cell that holds no piston does nothing.
pub(crate) fn tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if !w.kind_of(s).is_piston() {
    return;
  }
  let (facing, extended, powered) = read_piston(w, pos, s);
  let sticky = w.kind_of(s) == BlockKind::StickyPiston;
  if powered && !extended {
    extend(w, pos, facing, sticky);
  } else if !powered && extended {
    retract(w, pos, facing, sticky);
  }
}

/// Settles the head in state `s` at `pos` (R309): it stays only while the
/// extended base in the cell behind it, facing the same way, holds it.
pub(crate) fn update_head(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let facing = facing_of(w, s);
  let base = pos.offset(facing.opposite());
  let held = w.block(base).is_some_and(|b| {
    w.kind_of(b).is_piston()
      && facing_of(w, b) == facing
      && w.value(b, PropertyKey::Extended) == 1
  });
  if !held {
    w.put(pos, BlockStateId::AIR);
  }
}

/// Queues the pistons whose quasi-connection reads the cell `pos`: each
/// piston one step below a neighbour of `pos` (R309). The cell above `pos`
/// is skipped, as its piston is `pos` itself. Pistons are queued only lower
/// than `pos`, so the wakes end at the bottom of the world.
pub(crate) fn queue_near(w: &mut World, pos: BlockPos) {
  for d in Direction::ALL {
    if d == Direction::Up {
      continue;
    }
    let below = pos.offset(d).offset(Direction::Down);
    if w.kind_at(below).is_some_and(BlockKind::is_piston) {
      w.queue_update(below);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind};
  use crate::{SetBlockFlags, WorldEvent};
  use haiku_content::{
    BedPart, DoubleBlockHalf, DyeColor, ItemDrop, ItemKind, MineralKind,
    RockKind, WoodType,
  };

  /// The Redstone Block, a strong source of 15 on every side.
  fn source() -> BlockKind {
    BlockKind::MineralBlock(MineralKind::Redstone)
  }

  /// A stone block, a plain full cube that moves.
  fn stone() -> BlockKind {
    BlockKind::Rock(RockKind::Stone)
  }

  /// The kind at (`x`, `y`, `z`).
  fn kind(w: &World, x: i32, y: i32, z: i32) -> Option<BlockKind> {
    w.kind_at(BlockPos::new(x, y, z))
  }

  /// The `Extended` value of the piston at (`x`, `y`, `z`).
  fn extended(w: &World, x: i32, y: i32, z: i32) -> u8 {
    let s = w.block(BlockPos::new(x, y, z)).expect("loaded");
    w.value(s, PropertyKey::Extended)
  }

  /// Places a retracted piston at `pos` facing `d`, and settles the light
  /// (R309).
  fn piston_at(w: &mut World, pos: BlockPos, d: Direction, sticky: bool) {
    let k = if sticky {
      BlockKind::StickyPiston
    } else {
      BlockKind::Piston
    };
    let s = w.state_of(k);
    let s = w.with(s, PropertyKey::Facing, d.index() as u8);
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// Sets `pos` to air and settles the light (R309).
  fn clear(w: &mut World, pos: BlockPos) {
    w.set_block(pos, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    w.process_light(usize::MAX);
  }

  /// Advances `n` game ticks, running the due scheduled ticks (R309).
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  #[test]
  fn r309_a_powered_piston_pushes_one_block_one_cell() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    assert_eq!(kind(&w, 0, 64, -1), Some(stone()), "not yet powered");
    put_kind(&mut w, BlockPos::new(0, 64, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -2), Some(stone()), "pushed one cell");
    assert_eq!(kind(&w, 0, 64, -1), Some(BlockKind::PistonHead), "the head");
    assert_eq!(extended(&w, 0, 64, 0), 1, "the base reads extended");
  }

  #[test]
  fn r309_twelve_blocks_move_and_thirteen_do_not() {
    for (n, moves) in [(12_i32, true), (13_i32, false)] {
      let mut w = flat_world();
      for i in 1..=n {
        put_kind(&mut w, BlockPos::new(0, 64, -i), stone());
      }
      piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
      put_kind(&mut w, BlockPos::new(0, 64, 1), source());
      run_ticks(&mut w, MOVE_TICKS);
      if moves {
        assert_eq!(kind(&w, 0, 64, -n - 1), Some(stone()), "the {n}th");
        assert_eq!(extended(&w, 0, 64, 0), 1, "{n} blocks: it moves");
      } else {
        for i in 1..=n {
          assert_eq!(kind(&w, 0, 64, -i), Some(stone()), "{n}: cell {i}");
        }
        assert_eq!(extended(&w, 0, 64, 0), 0, "{n} blocks: no move");
      }
    }
  }

  #[test]
  fn r309_an_obsidian_block_in_the_line_stops_the_push() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    put_kind(&mut w, BlockPos::new(0, 64, -2), BlockKind::Obsidian);
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 64, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -1), Some(stone()), "the stone stays");
    assert_eq!(kind(&w, 0, 64, -2), Some(BlockKind::Obsidian), "immovable");
    assert_eq!(extended(&w, 0, 64, 0), 0, "the piston does not extend");
  }

  #[test]
  fn r528_no_stronghold_block_that_is_fixed_or_holds_an_item_moves() {
    let mut fixed: Vec<BlockKind> = BlockKind::STRONGHOLD
      .into_iter()
      .filter(|k| k.is_stronghold_unbreakable())
      .collect();
    // A pedestal holds an item, so its block-entity flag stops the push.
    fixed.push(BlockKind::Pedestal);
    fixed.push(BlockKind::KeystonePedestal);
    for block in fixed {
      let mut w = flat_world();
      put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
      put_kind(&mut w, BlockPos::new(0, 64, -2), block);
      piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
      put_kind(&mut w, BlockPos::new(0, 64, 1), source());
      run_ticks(&mut w, MOVE_TICKS);
      assert_eq!(kind(&w, 0, 64, -1), Some(stone()), "{block:?}: stays");
      assert_eq!(kind(&w, 0, 64, -2), Some(block), "{block:?} is fixed");
      assert_eq!(extended(&w, 0, 64, 0), 0, "{block:?}: no extension");
    }
  }

  #[test]
  fn r309_a_sticky_piston_pulls_its_block_back_on_retract() {
    let mut w = flat_world();
    let src = BlockPos::new(0, 64, 1);
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, true);
    put_kind(&mut w, src, source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -2), Some(stone()), "pushed out");
    clear(&mut w, src);
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -1), Some(stone()), "pulled back");
    assert_eq!(kind(&w, 0, 64, -2), Some(BlockKind::Air), "the cell left");
    assert_eq!(extended(&w, 0, 64, 0), 0, "retracted");
  }

  #[test]
  fn r309_a_plain_piston_leaves_its_block_when_it_retracts() {
    let mut w = flat_world();
    let src = BlockPos::new(0, 64, 1);
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    put_kind(&mut w, src, source());
    run_ticks(&mut w, MOVE_TICKS);
    clear(&mut w, src);
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -2), Some(stone()), "left in place");
    assert_eq!(kind(&w, 0, 64, -1), Some(BlockKind::Air), "head gone");
  }

  #[test]
  fn r309_a_slime_block_drags_the_block_beside_it_in_the_push() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 65, -1), BlockKind::SlimeBlock);
    put_kind(&mut w, BlockPos::new(1, 65, -1), stone());
    piston_at(&mut w, BlockPos::new(0, 65, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 65, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    let slime = Some(BlockKind::SlimeBlock);
    assert_eq!(kind(&w, 0, 65, -2), slime, "the slime moved");
    assert_eq!(kind(&w, 1, 65, -2), Some(stone()), "dragged sideways");
    assert_eq!(kind(&w, 1, 65, -1), Some(BlockKind::Air), "left behind");
  }

  #[test]
  fn r309_a_honey_block_does_not_drag_a_slime_block() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 65, -1), BlockKind::HoneyBlock);
    put_kind(&mut w, BlockPos::new(1, 65, -1), BlockKind::SlimeBlock);
    piston_at(&mut w, BlockPos::new(0, 65, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 65, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    let honey = Some(BlockKind::HoneyBlock);
    assert_eq!(kind(&w, 0, 65, -2), honey, "the honey moved");
    let slime = Some(BlockKind::SlimeBlock);
    assert_eq!(kind(&w, 1, 65, -1), slime, "the slime stays");
  }

  #[test]
  fn r309_a_flimsy_block_in_front_is_popped_by_the_push() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, -1), BlockKind::RedstoneWire);
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 64, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -1), Some(BlockKind::PistonHead), "the head");
    assert_eq!(kind(&w, 0, 64, -2), Some(BlockKind::Air), "not moved");
    assert_eq!(extended(&w, 0, 64, 0), 1, "the push went through");
  }

  #[test]
  fn r652_a_banner_in_front_is_popped_and_its_entity_is_told_of() {
    let mut w = flat_world();
    let banner = BlockKind::Banner(haiku_content::DyeColor::Red);
    let at = BlockPos::new(0, 64, -1);
    put_kind(&mut w, at, banner);
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    w.drain_events();
    put_kind(&mut w, BlockPos::new(0, 64, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -2), Some(BlockKind::Air), "not moved");
    let events = w.drain_events();
    let place = |wanted: fn(&WorldEvent) -> bool| {
      events.iter().position(wanted).expect("the event came")
    };
    // The drop comes first, so that it can take the layers (R652).
    let drop = place(|e| matches!(e, WorldEvent::DropItems { .. }));
    let lost = place(|e| matches!(e, WorldEvent::BlockEntityLost { .. }));
    assert!(drop < lost);
  }

  #[test]
  fn r309_power_from_the_cell_above_extends_the_piston() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(1, 65, 0), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -2), Some(stone()), "quasi-powered");
    assert_eq!(extended(&w, 0, 64, 0), 1, "from the cell above");
  }

  #[test]
  fn r309_power_from_the_front_does_not_extend_the_piston() {
    let mut w = flat_world();
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 64, -1), source());
    assert_eq!(extended(&w, 0, 64, 0), 0, "the front is not counted");
  }

  #[test]
  fn r309_the_head_goes_when_its_base_is_removed() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    let base = BlockPos::new(0, 64, 0);
    piston_at(&mut w, base, Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 64, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -1), Some(BlockKind::PistonHead), "the head");
    clear(&mut w, base);
    assert_eq!(kind(&w, 0, 64, -1), Some(BlockKind::Air), "the head went");
  }

  #[test]
  fn r309_a_powered_cube_beside_the_piston_powers_it_through_the_cube() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    // The stone behind the piston carries the strong power of the source
    // behind it, and the piston takes a carried cube's power (L2124).
    put_kind(&mut w, BlockPos::new(0, 64, 1), stone());
    put_kind(&mut w, BlockPos::new(0, 64, 2), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(extended(&w, 0, 64, 0), 1, "the carried power reaches it");
    assert_eq!(kind(&w, 0, 64, -2), Some(stone()), "the front moved");
  }

  #[test]
  fn r309_a_powered_piston_moves_two_ticks_after_its_power_arrives() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 64, 1), source());
    run_ticks(&mut w, MOVE_TICKS - 1);
    assert_eq!(extended(&w, 0, 64, 0), 0, "the motion is still waiting");
    run_ticks(&mut w, 1);
    assert_eq!(extended(&w, 0, 64, 0), 1, "the move on the second tick");
  }

  #[test]
  fn r309_a_push_that_cuts_its_own_power_swings_back_without_a_cascade() {
    // A Sticky Piston faces east with a Slime Block in front of it and a
    // Redstone Block on the slime. The redstone reaches the piston only
    // through the cell above it, so the push carries the redstone away and
    // the piston loses its power; the pull brings it back. Each swing waits
    // for its tick, so the loop runs on the ticks and never in one cascade.
    let mut w = flat_world();
    let base = BlockPos::new(0, 65, 0);
    piston_at(&mut w, base, Direction::East, true);
    put_kind(&mut w, BlockPos::new(1, 65, 0), BlockKind::SlimeBlock);
    put_kind(&mut w, BlockPos::new(1, 66, 0), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(extended(&w, 0, 65, 0), 1, "the push");
    let slime = Some(BlockKind::SlimeBlock);
    assert_eq!(kind(&w, 2, 65, 0), slime, "the slime moved out");
    assert_eq!(kind(&w, 2, 66, 0), Some(source()), "the redstone too");
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(extended(&w, 0, 65, 0), 0, "the pull brings it back");
    assert_eq!(kind(&w, 1, 66, 0), Some(source()), "the redstone returns");
    assert_eq!(kind(&w, 1, 65, 0), slime, "the slime returns");
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(extended(&w, 0, 65, 0), 1, "the power returns, so it pushes");
    run_ticks(&mut w, 12);
  }

  /// The items dropped in `w` since its events were last drained (R572).
  fn dropped(w: &mut World) -> Vec<ItemDrop> {
    let mut out = Vec::new();
    for e in w.drain_events() {
      if let WorldEvent::DropItems { drops, .. } = e {
        out.extend(drops);
      }
    }
    out
  }

  /// Writes the two halves of a block, then settles both (R572).
  fn put_halves(w: &mut World, halves: [(BlockPos, BlockStateId); 2]) {
    for (p, s) in halves {
      w.put_quiet(p, s);
    }
    w.notify(&halves.map(|(p, _)| p));
    w.process_light(usize::MAX);
  }

  /// Pushes the cell `target` with a new piston on its side `from`, and
  /// returns what the push drops (R572).
  fn push_from(
    w: &mut World,
    target: BlockPos,
    from: Direction,
  ) -> Vec<ItemDrop> {
    let base = target.offset(from);
    piston_at(w, base, from.opposite(), false);
    w.drain_events();
    put_kind(w, base.offset(from), source());
    run_ticks(w, MOVE_TICKS);
    dropped(w)
  }

  #[test]
  fn r572_a_piston_does_not_extend_out_of_the_world() {
    let mut w = flat_world();
    let h = w.dimension.heights;
    let ends = [(h.max_y(), Direction::Up), (h.min_y, Direction::Down)];
    for (y, d) in ends {
      piston_at(&mut w, BlockPos::new(0, y, 0), d, false);
      put_kind(&mut w, BlockPos::new(1, y, 0), source());
      run_ticks(&mut w, MOVE_TICKS);
      assert_eq!(kind(&w, 0, y, 0), Some(BlockKind::Piston));
      assert_eq!(extended(&w, 0, y, 0), 0, "layer {y}: no room");
    }
  }

  #[test]
  fn r572_a_piston_does_not_push_a_block_out_of_the_world() {
    let mut w = flat_world();
    let top = w.dimension.heights.max_y();
    put_kind(&mut w, BlockPos::new(0, top, 0), stone());
    let base = BlockPos::new(0, top - 1, 0);
    piston_at(&mut w, base, Direction::Up, false);
    put_kind(&mut w, base.offset(Direction::East), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, top, 0), Some(stone()), "it stays");
    assert_eq!(extended(&w, 0, top - 1, 0), 0, "no extension");
  }

  #[test]
  fn r572_a_slime_block_on_the_top_layer_moves_sideways() {
    let mut w = flat_world();
    let top = w.dimension.heights.max_y();
    put_kind(&mut w, BlockPos::new(0, top, -1), BlockKind::SlimeBlock);
    let base = BlockPos::new(0, top, 0);
    piston_at(&mut w, base, Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, top, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    let slime = Some(BlockKind::SlimeBlock);
    assert_eq!(kind(&w, 0, top, -2), slime, "the slime moved");
    assert_eq!(extended(&w, 0, top, 0), 1, "the piston extended");
  }

  #[test]
  fn r572_a_push_on_either_half_of_a_door_drops_one_door() {
    let door = BlockKind::WoodDoor(WoodType::Oak);
    let low = BlockPos::new(0, 64, -1);
    let high = low.offset(Direction::Up);
    for (hit, other) in [(low, high), (high, low)] {
      let mut w = flat_world();
      let lower = w.state_of(door);
      let upper = w.with(
        lower,
        PropertyKey::DoubleBlockHalf,
        DoubleBlockHalf::Upper.index(),
      );
      put_halves(&mut w, [(low, lower), (high, upper)]);
      let item = w.content().items.id(ItemKind::Block(door));
      let drops = push_from(&mut w, hit, Direction::South);
      assert_eq!(drops, vec![ItemDrop { item, count: 1 }], "{hit:?}");
      assert_eq!(w.kind_at(hit), Some(BlockKind::PistonHead), "{hit:?}");
      assert_eq!(w.kind_at(other), Some(BlockKind::Air), "{hit:?}");
    }
  }

  #[test]
  fn r572_a_push_on_either_half_of_a_bed_drops_one_bed() {
    let bed = BlockKind::Bed(DyeColor::Red);
    // The default bed points north, so its head lies at the lower z.
    let near = BlockPos::new(0, 64, 0);
    let far = near.offset(Direction::North);
    for (hit, other) in [(near, far), (far, near)] {
      let mut w = flat_world();
      let foot = w.state_of(bed);
      let head = w.with(foot, PropertyKey::BedPart, BedPart::Head.index());
      put_halves(&mut w, [(near, foot), (far, head)]);
      let item = w.content().items.id(ItemKind::Block(bed));
      let drops = push_from(&mut w, hit, Direction::West);
      assert_eq!(drops, vec![ItemDrop { item, count: 1 }], "{hit:?}");
      assert_eq!(w.kind_at(hit), Some(BlockKind::PistonHead), "{hit:?}");
      assert_eq!(w.kind_at(other), Some(BlockKind::Air), "{hit:?}");
    }
  }

  #[test]
  fn r602_a_piston_pushes_nothing_into_an_empty_warded_cell() {
    let mut w = flat_world();
    let ward = BlockPos::new(0, 64, -2);
    w.set_wards(vec![(ward, ward)]);
    put_kind(&mut w, BlockPos::new(0, 64, -1), stone());
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 64, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -1), Some(stone()), "it stays");
    assert_eq!(kind(&w, 0, 64, -2), Some(BlockKind::Air));
    assert_eq!(extended(&w, 0, 64, 0), 0, "the piston does not extend");
  }

  #[test]
  fn r602_a_slime_block_drags_nothing_out_of_a_ward() {
    let mut w = flat_world();
    let ward = BlockPos::new(1, 65, -1);
    w.set_wards(vec![(ward, ward)]);
    put_kind(&mut w, BlockPos::new(0, 65, -1), BlockKind::SlimeBlock);
    put_kind(&mut w, ward, stone());
    piston_at(&mut w, BlockPos::new(0, 65, 0), Direction::North, false);
    put_kind(&mut w, BlockPos::new(0, 65, 1), source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(w.kind_at(ward), Some(stone()));
    let slime = Some(BlockKind::SlimeBlock);
    assert_eq!(kind(&w, 0, 65, -1), slime, "nothing moves");
    assert_eq!(extended(&w, 0, 65, 0), 0);
  }

  #[test]
  fn r602_a_sticky_piston_pulls_nothing_out_of_a_ward() {
    let mut w = flat_world();
    let (src, ward) = (BlockPos::new(0, 64, 1), BlockPos::new(0, 64, -2));
    piston_at(&mut w, BlockPos::new(0, 64, 0), Direction::North, true);
    put_kind(&mut w, src, source());
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(kind(&w, 0, 64, -1), Some(BlockKind::PistonHead));
    put_kind(&mut w, ward, stone());
    w.set_wards(vec![(ward, ward)]);
    clear(&mut w, src);
    run_ticks(&mut w, MOVE_TICKS);
    assert_eq!(extended(&w, 0, 64, 0), 0, "it goes back");
    assert_eq!(kind(&w, 0, 64, -1), Some(BlockKind::Air), "with nothing");
    assert_eq!(w.kind_at(ward), Some(stone()));
  }
}
