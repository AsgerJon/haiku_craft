//! Redstone Torches, standing and on a wall: the power a lit torch gives,
//! the inversion of its mount, its two-tick delay, and its burnout (Spec
//! 5.7.2, 5.8.1; R303).
//!
//! A torch is lit by default. It wants to be unlit while its mount receives
//! power, and lit while the mount receives none. A change of wish is carried
//! out by a scheduled tick two ticks later, and that tick asks again before
//! it toggles. Each toggle is recorded by its game time. A toggle that would
//! follow eight toggles within the last 60 ticks burns the torch out: it
//! stays unlit, and its recheck runs 160 ticks later. Its smoke is not drawn
//! (gap, R303).
//!
//! A lit torch gives 15 to every neighbour except its mount, and strong
//! power to the block above it (L2142, L2183). A torch wakes for any change
//! within two blocks of it, since a change two blocks away can reach its
//! mount through one block (R303). The toggle records live in the world's
//! memory only, so a world that is saved and loaded forgets them (gap).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::World;
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks from a change of input to the toggle: 2 ticks, 0.1 s (L2180).
pub(crate) const TOGGLE_DELAY_TICKS: u32 = 2;

/// Toggles within the window that burn the torch out on the next one: 8,
/// so the ninth toggle within the window burns it out (L2182, R303).
pub(crate) const BURNOUT_TOGGLES: usize = 8;

/// The toggle window: 60 ticks, 3 s (L2182). APPROX: the spec gives no
/// boundary, so a toggle exactly 60 ticks old still counts (R303).
pub(crate) const BURNOUT_WINDOW_TICKS: u64 = 60;

/// Ticks from a burnout to its recheck: 160 ticks, 8 s (L2182).
pub(crate) const BURNOUT_RECHECK_TICKS: u32 = 160;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a torch keeps: the game times of its toggles that still count, and
/// whether it burnt out and waits for its recheck (L2182, R303).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TorchRecord {
  /// Game times of the toggles that still count, oldest first.
  toggles: Vec<u64>,
  /// Whether the torch burnt out and waits for its recheck.
  burnt: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TorchRecord {
  /// Whether the torch burnt out and waits for its recheck.
  pub(crate) fn burnt(&self) -> bool {
    self.burnt
  }
}

/// Whether the block at `pos` is a Redstone Torch, lit or not (R303).
pub(crate) fn is_torch_at(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos).is_some_and(BlockKind::is_redstone_torch)
}

/// The block that the torch in state `s` at `pos` is attached to (L2180,
/// L2183): the block below a standing torch, or the block that its facing
/// points away from, for a wall torch (R303).
pub(crate) fn mount(w: &World, pos: BlockPos, s: BlockStateId) -> BlockPos {
  if w.kind_of(s) == BlockKind::RedstoneWallTorch {
    let raw = w.value(s, PropertyKey::HorizontalFacing);
    let facing = Direction::HORIZONTAL[usize::from(raw)];
    pos.offset(facing.opposite())
  } else {
    pos.offset(Direction::Down)
  }
}

/// The state of the torch at `pos` when it is lit, or `None` (R303).
fn lit_state(w: &World, pos: BlockPos) -> Option<BlockStateId> {
  let s = w.block(pos)?;
  let torch = w.kind_of(s).is_redstone_torch();
  (torch && w.value(s, PropertyKey::Lit) == 1).then_some(s)
}

/// Whether the lit torch at `src` gives power to `to`: every neighbour
/// except its mount (L2142, R303).
pub(crate) fn gives_power(w: &World, src: BlockPos, to: BlockPos) -> bool {
  lit_state(w, src).is_some_and(|s| mount(w, src, s) != to)
}

/// Whether the lit torch at `src` gives strong power to `to`: the block
/// above it (L2142, R303).
pub(crate) fn gives_strong(w: &World, src: BlockPos, to: BlockPos) -> bool {
  lit_state(w, src).is_some() && to == src.offset(Direction::Up)
}

/// Whether the torch in state `s` at `pos` wants to be lit: its mount
/// receives no power (L2180, R303).
fn wants_lit(w: &World, pos: BlockPos, s: BlockStateId) -> bool {
  w.power_at(mount(w, pos, s)) == 0
}

/// Whether the torch at `pos` burnt out and waits for its recheck (R303).
fn burnt(w: &World, pos: BlockPos) -> bool {
  w.torch_record(pos).is_some_and(TorchRecord::burnt)
}

/// The toggles of the torch at `pos` that fall within the window ending at
/// game time `now` (L2182, R303).
fn recent(w: &World, pos: BlockPos, now: u64) -> usize {
  w.torch_record(pos).map_or(0, |r| {
    r.toggles
      .iter()
      .filter(|&&t| now.saturating_sub(t) <= BURNOUT_WINDOW_TICKS)
      .count()
  })
}

/// Records a toggle of the torch at `pos` at game time `now`, and drops the
/// toggles that have left the window (L2182, R303).
fn record_toggle(w: &mut World, pos: BlockPos, now: u64) {
  let record = w.torch_record_mut(pos);
  record
    .toggles
    .retain(|&t| now.saturating_sub(t) <= BURNOUT_WINDOW_TICKS);
  record.toggles.push(now);
}

/// Sets the lit state of the torch at `pos`, in state `s`. A change is
/// written with light work only and its neighbours are queued, so the
/// power it gives reaches them in the same cascade (R303).
fn set_lit(w: &mut World, pos: BlockPos, s: BlockStateId, lit: bool) {
  let next = w.with(s, PropertyKey::Lit, u8::from(lit));
  if next != s {
    w.put_quiet(pos, next);
    w.notify(&[pos]);
  }
}

/// Burns the torch at `pos`, in state `s`, out: its toggles are forgotten,
/// it is unlit, and its recheck is due in `BURNOUT_RECHECK_TICKS` (L2182,
/// R303).
fn burn_out(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let record = w.torch_record_mut(pos);
  record.toggles.clear();
  record.burnt = true;
  set_lit(w, pos, s, false);
  let off = w.with(s, PropertyKey::Lit, 0);
  w.schedule_state(pos, off, BURNOUT_RECHECK_TICKS);
}

/// Runs the scheduled tick of the torch at `pos` (L2180, L2182; R303). A
/// burnt torch ends its burnout and rechecks. Any other torch that wants
/// the other state toggles, unless the toggle is the ninth within the
/// window, which burns it out. A cell that holds no torch does nothing.
pub(crate) fn tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if !w.kind_of(s).is_redstone_torch() {
    return;
  }
  if burnt(w, pos) {
    w.clear_torch_record(pos);
  }
  let lit = w.value(s, PropertyKey::Lit) == 1;
  let want = wants_lit(w, pos, s);
  if lit == want {
    return;
  }
  let now = w.game_time;
  if recent(w, pos, now) >= BURNOUT_TOGGLES {
    burn_out(w, pos, s);
  } else {
    record_toggle(w, pos, now);
    set_lit(w, pos, s, want);
  }
}

/// Settles the torch at `pos`, in state `s`, when a neighbour changes
/// (L2180; R303). A burnt torch waits for its recheck. A torch whose wish
/// differs from its state schedules its toggle for 2 ticks on, and keeps
/// that tick when one already waits. A torch that wants its state cancels
/// a toggle that waits.
pub(crate) fn update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  if burnt(w, pos) {
    return;
  }
  let lit = w.value(s, PropertyKey::Lit) == 1;
  if wants_lit(w, pos, s) == lit {
    let block = w.content().blocks.block_of(s);
    w.cancel_tick(pos, block);
  } else {
    w.schedule_state(pos, s, TOGGLE_DELAY_TICKS);
  }
}

/// Queues every Redstone Torch within two blocks of `pos` for an update
/// (R303). The power of a torch's mount can change through any block next
/// to it, so a change within two blocks can reach the torch. A torch does
/// not wake other torches, so the wake does not loop.
pub(crate) fn queue_torches_near(w: &mut World, pos: BlockPos) {
  for dx in -2_i32..=2 {
    for dy in -2_i32..=2 {
      for dz in -2_i32..=2 {
        let reach = dx.abs() + dy.abs() + dz.abs();
        if reach == 0 || reach > 2 {
          continue;
        }
        let p = pos.add(dx, dy, dz);
        if is_torch_at(w, p) {
          w.queue_update(p);
        }
      }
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
  use crate::SetBlockFlags;
  use haiku_content::{MineralKind, RockKind};

  /// The stone that the torches stand on or hang from.
  fn stone() -> BlockKind {
    BlockKind::Rock(RockKind::Stone)
  }

  /// A Redstone Block, a strong source of 15 on every side.
  fn source() -> BlockKind {
    BlockKind::MineralBlock(MineralKind::Redstone)
  }

  /// Whether the torch at `pos` is lit.
  fn lit(w: &World, pos: BlockPos) -> bool {
    let s = w.block(pos).expect("loaded");
    w.value(s, PropertyKey::Lit) == 1
  }

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u64) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  /// Advances the game clock to game time `t`, which must not lie in the
  /// past.
  fn advance_to(w: &mut World, t: u64) {
    let n = t.checked_sub(w.game_time).expect("time moves forward");
    run_ticks(w, n);
  }

  /// Puts a Redstone Block beside the stone at (0, 64, 0) when `on`, at
  /// (0, 64, 1), and takes it away when not.
  fn set_input(w: &mut World, on: bool) {
    let src = BlockPos::new(0, 64, 1);
    put_kind(w, src, if on { source() } else { BlockKind::Air });
  }

  /// A stone cube at (0, 64, 0) with a standing torch on it at (0, 65, 0).
  fn standing_torch() -> (World, BlockPos) {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, 0), stone());
    let torch = BlockPos::new(0, 65, 0);
    put_kind(&mut w, torch, BlockKind::RedstoneTorch);
    (w, torch)
  }

  /// The standing torch of `standing_torch`, driven through nine toggles
  /// that flip its input every 4 ticks. It is burnt out at game time 34.
  fn burn_standing_torch() -> (World, BlockPos) {
    let (mut w, torch) = standing_torch();
    for k in 0..9u64 {
      advance_to(&mut w, 4 * k);
      set_input(&mut w, k % 2 == 0);
    }
    advance_to(&mut w, 34);
    (w, torch)
  }

  /// Places a Redstone Wall Torch at `pos`, with its facing pointing away
  /// from the wall it hangs from.
  fn wall_torch(w: &mut World, pos: BlockPos, facing: Direction) {
    let index = Direction::HORIZONTAL
      .iter()
      .position(|&d| d == facing)
      .expect("a horizontal facing");
    let s = w.state_of(BlockKind::RedstoneWallTorch);
    let s = w.with(s, PropertyKey::HorizontalFacing, index as u8);
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  #[test]
  fn r303_a_torch_on_a_powered_block_turns_off_after_exactly_2_ticks() {
    let (mut w, torch) = standing_torch();
    assert!(lit(&w, torch), "lit by default");
    set_input(&mut w, true);
    assert!(lit(&w, torch), "the toggle waits");
    run_ticks(&mut w, 1);
    assert!(lit(&w, torch), "still lit after 1 tick");
    run_ticks(&mut w, 1);
    assert!(!lit(&w, torch), "unlit after exactly 2 ticks");
    assert!(!burnt(&w, torch), "one toggle does not burn it out");
  }

  #[test]
  fn r303_a_torch_relights_2_ticks_after_its_input_goes_away() {
    let (mut w, torch) = standing_torch();
    set_input(&mut w, true);
    run_ticks(&mut w, 2);
    assert!(!lit(&w, torch), "unlit after 2 ticks");
    set_input(&mut w, false);
    run_ticks(&mut w, 1);
    assert!(!lit(&w, torch), "still unlit after 1 tick");
    run_ticks(&mut w, 1);
    assert!(lit(&w, torch), "lit again after 2 ticks");
  }

  #[test]
  fn r303_a_pending_toggle_is_cancelled_when_the_input_returns() {
    let (mut w, torch) = standing_torch();
    set_input(&mut w, true);
    run_ticks(&mut w, 1);
    set_input(&mut w, false);
    run_ticks(&mut w, 1);
    assert!(lit(&w, torch), "the input went back: still lit at 2 ticks");
    run_ticks(&mut w, 5);
    assert!(lit(&w, torch), "and no toggle comes later");
  }

  #[test]
  fn r303_nine_toggles_in_60_ticks_burn_the_torch_out() {
    let (mut w, torch) = standing_torch();
    // The input flips every 4 ticks, so the torch toggles at 2, 6, 10, ...
    for k in 0..8u64 {
      advance_to(&mut w, 4 * k);
      set_input(&mut w, k % 2 == 0);
    }
    advance_to(&mut w, 31);
    assert!(lit(&w, torch), "the eighth toggle, at 30, lights it");
    assert!(!burnt(&w, torch), "eight toggles do not burn it out");
    advance_to(&mut w, 32);
    set_input(&mut w, true);
    advance_to(&mut w, 33);
    assert!(lit(&w, torch), "the ninth toggle is due at 34");
    run_ticks(&mut w, 1);
    assert!(!lit(&w, torch), "the ninth toggle leaves it unlit");
    assert!(burnt(&w, torch), "and burns it out");
  }

  #[test]
  fn r303_a_burnt_torch_relights_160_ticks_later() {
    let (mut w, torch) = burn_standing_torch();
    assert!(!lit(&w, torch), "unlit at the burnout, 34");
    assert!(burnt(&w, torch), "burnt at the burnout, 34");
    set_input(&mut w, false);
    advance_to(&mut w, 193);
    assert!(!lit(&w, torch), "still unlit 159 ticks after the burnout");
    advance_to(&mut w, 194);
    assert!(lit(&w, torch), "relit 160 ticks after the burnout");
    assert!(!burnt(&w, torch), "the recheck clears the burnout");
  }

  #[test]
  fn r303_toggles_spread_past_the_window_never_burn_out() {
    let (mut w, torch) = standing_torch();
    // The input flips every 8 ticks, so the torch toggles every 8 ticks and
    // at most seven toggles fall within 60 ticks of each other.
    for k in 0..12u64 {
      advance_to(&mut w, 8 * k);
      set_input(&mut w, k % 2 == 0);
    }
    advance_to(&mut w, 92);
    assert!(lit(&w, torch), "the last toggle, due at 90, lights it");
    assert!(!burnt(&w, torch), "no window holds nine toggles");
  }

  #[test]
  fn r303_a_wall_torch_turns_off_when_its_mount_is_powered() {
    let mut w = flat_world();
    let mount = BlockPos::new(3, 64, 0);
    put_kind(&mut w, mount, stone());
    let torch = BlockPos::new(4, 64, 0);
    wall_torch(&mut w, torch, Direction::East);
    assert!(lit(&w, torch), "lit by default");
    put_kind(&mut w, BlockPos::new(3, 64, 1), source());
    run_ticks(&mut w, 1);
    assert!(lit(&w, torch), "the toggle waits 2 ticks");
    run_ticks(&mut w, 1);
    assert!(!lit(&w, torch), "unlit after 2 ticks, as the standing torch");
  }

  #[test]
  fn r303_a_wall_torch_gives_power_to_its_neighbours_but_not_its_mount() {
    let mut w = flat_world();
    let mount = BlockPos::new(3, 64, 0);
    put_kind(&mut w, mount, stone());
    let torch = BlockPos::new(4, 64, 0);
    wall_torch(&mut w, torch, Direction::East);
    assert_eq!(w.power_at(mount), 0, "the torch does not power its mount");
    let beside = BlockPos::new(4, 64, 1);
    assert_eq!(w.power_at(beside), 15, "a neighbour gets 15");
  }

  #[test]
  fn r303_power_that_reaches_the_mount_through_dust_turns_the_torch_off() {
    let (mut w, torch) = standing_torch();
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::RedstoneWire);
    put_kind(&mut w, BlockPos::new(2, 64, 0), source());
    run_ticks(&mut w, 2);
    assert!(!lit(&w, torch), "the dust carried the power to the mount");
  }

  #[test]
  fn r303_a_torch_that_leaves_its_cell_forgets_its_burnout() {
    let (mut w, torch) = burn_standing_torch();
    assert!(burnt(&w, torch));
    put_kind(&mut w, torch, BlockKind::Air);
    assert!(w.torch_record(torch).is_none(), "the record leaves with it");
    put_kind(&mut w, torch, BlockKind::RedstoneTorch);
    assert!(!burnt(&w, torch), "a new torch has no burnout");
  }
}
