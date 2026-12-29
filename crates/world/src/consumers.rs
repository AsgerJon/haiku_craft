//! Power-driven blocks (Spec 5.7.3 (L2159 to L2169), 5.8.10 (L2234 to
//! L2237); R305): the Redstone Lamp, the Copper Bulb, the Note Block, and
//! TNT. Each reads its power when a block update reaches it.
//!
//! - Redstone Lamp: lit at once when powered. When its power is lost it goes
//!   out 4 ticks later (L2161). The off tick rechecks the power when it
//!   runs, and a power that returns before it cancels it.
//! - Copper Bulb: a rising signal, from unpowered to powered, flips `Lit`
//!   (L2169, L2236). `Powered` keeps the input seen at the last update, so a
//!   held signal flips nothing and a falling one only clears `Powered`. A
//!   lit bulb reads 15 to a comparator behind it (`analog`).
//! - Note Block: a rising signal plays its note once (L2163). The play is a
//!   `WorldEvent::NotePlayed` with the pitch `pitch` gives. The instrument
//!   and the sound are gaps (L2163, L6354).
//! - Doors (R372): a wooden or iron door opens at a rising signal and closes
//!   at a falling one (L2162). The rule is in `door.rs`.
//! - Trapdoors (R373): a wooden or iron trapdoor follows the same edge rule
//!   (L2162). The rule is in `trapdoor.rs`.
//! - Fence gates (R625): a gate follows the same edge rule (L2162). The rule
//!   is in `fence_gate.rs`.
//! - Bell (R576): a rising signal rings it once (L2173). The rule is in
//!   `bell.rs`.
//! - TNT: primes at once when powered (L2168, 5.6.4), through the same
//!   `WorldEvent::TntPrimed` that fire uses. With the TNT-explodes rule off,
//!   nothing happens (L1838).
//!
//! A carried cube powers these consumers when it is a full cube too (L2124,
//! `redstone::power_from`). APPROX: a bulb or note block placed beside a
//! signal counts that as a rising signal at its first update, since the spec
//! gives no placement rule.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::bell;
use crate::door;
use crate::fence_gate;
use crate::redstone::{self, MAX_POWER};
use crate::trapdoor;
use crate::{World, WorldEvent};
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks from the loss of power to a lit lamp going out: 4 ticks, 0.2 s
/// (L2161; R305).
pub(crate) const LAMP_OFF_TICKS: u32 = 4;

/// Steps of the note pitch per octave: 12 semitones, so the pitch doubles
/// every 12 steps (L2163, L6354; R305).
const STEPS_PER_OCTAVE: f64 = 12.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the cell at `pos` receives any power from its neighbours (Spec
/// 5.7.1; R305).
fn is_powered(w: &World, pos: BlockPos) -> bool {
  redstone::power_at(w, pos) > 0
}

/// The pitch factor of note `note`: 2 to the power of `note` over 12 (L2163,
/// L6354; R305). Note 0 is 1.0 and note 24 is 4.0.
pub(crate) fn pitch(note: u8) -> f64 {
  2_f64.powf(f64::from(note) / STEPS_PER_OCTAVE)
}

/// The reading a comparator gets from the block at `pos` (L2153, L2169;
/// R305). A Copper Bulb reads 15 when lit and 0 when unlit. Any other block
/// has no reading, and so does a cell that is not loaded.
pub(crate) fn analog(w: &World, pos: BlockPos) -> Option<u8> {
  let s = w.block(pos)?;
  if !matches!(w.kind_of(s), BlockKind::CopperBulb(_)) {
    return None;
  }
  let lit = w.value(s, PropertyKey::Lit) == 1;
  Some(if lit { MAX_POWER } else { 0 })
}

/// Settles the power-driven block in state `s` at `pos` after a neighbour
/// change (L2161 to L2169; R305). Each kind has its own rule, and a kind
/// that is not a power consumer does nothing.
pub(crate) fn update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  match w.kind_of(s) {
    BlockKind::RedstoneLamp => lamp_update(w, pos, s),
    BlockKind::CopperBulb(_) => bulb_update(w, pos, s),
    BlockKind::NoteBlock => note_update(w, pos, s),
    BlockKind::Tnt => tnt_update(w, pos),
    // R372, R420, R423: a door opens and closes with its power edge (L2162).
    BlockKind::WoodDoor(_)
    | BlockKind::IronDoor
    | BlockKind::CopperDoor(_)
    | BlockKind::WaxedCopperDoor(_) => {
      door::power_update(w, pos, s);
    }
    // R373, R420, R423: a trapdoor opens and closes with its power edge
    // (L2162).
    BlockKind::WoodTrapdoor(_)
    | BlockKind::IronTrapdoor
    | BlockKind::CopperTrapdoor(_)
    | BlockKind::WaxedCopperTrapdoor(_) => {
      trapdoor::power_update(w, pos, s);
    }
    // R625: a fence gate opens and shuts with its power edge (L2162).
    BlockKind::FenceGate(_) => fence_gate::power_update(w, pos, s),
    // R576: a bell rings at a rising signal (L2173).
    BlockKind::Bell => bell::power_update(w, pos, s),
    _ => {}
  }
}

/// Settles the lamp at `pos` in state `s` (L2161; R305). A powered lamp is
/// lit at once and cancels any wait. An unpowered lit lamp waits
/// `LAMP_OFF_TICKS` before it goes out. An unpowered unlit lamp has no wait.
fn lamp_update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let block = w.content().blocks.block_of(s);
  let lit = w.value(s, PropertyKey::Lit) == 1;
  if is_powered(w, pos) {
    w.cancel_tick(pos, block);
    if !lit {
      let next = w.with(s, PropertyKey::Lit, 1);
      w.put(pos, next);
    }
  } else if lit {
    w.schedule_state(pos, s, LAMP_OFF_TICKS);
  } else {
    w.cancel_tick(pos, block);
  }
}

/// Runs the scheduled tick of the lamp at `pos` (L2161; R305). The cell is
/// checked again: a cell that holds no lamp, a lamp that is powered, and an
/// unlit lamp all do nothing. Otherwise the lamp goes out.
pub(crate) fn tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if w.kind_of(s) != BlockKind::RedstoneLamp || is_powered(w, pos) {
    return;
  }
  if w.value(s, PropertyKey::Lit) == 0 {
    return;
  }
  let next = w.with(s, PropertyKey::Lit, 0);
  w.put(pos, next);
}

/// Settles the copper bulb at `pos` in state `s` (L2169, L2236; R305). A
/// rising signal flips `Lit`, and `Powered` follows the input, so a held
/// signal flips nothing. A falling signal only clears `Powered`.
fn bulb_update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let powered = is_powered(w, pos);
  if powered == (w.value(s, PropertyKey::Powered) == 1) {
    return;
  }
  let mut next = w.with(s, PropertyKey::Powered, u8::from(powered));
  if powered {
    let lit = w.value(s, PropertyKey::Lit);
    next = w.with(next, PropertyKey::Lit, u8::from(lit == 0));
  }
  w.put(pos, next);
}

/// Settles the note block at `pos` in state `s` (L2163; R305). `Powered`
/// follows the input, and the note is played only on the rising edge, so a
/// held signal plays nothing more.
fn note_update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let powered = is_powered(w, pos);
  if powered == (w.value(s, PropertyKey::Powered) == 1) {
    return;
  }
  let next = w.with(s, PropertyKey::Powered, u8::from(powered));
  w.put(pos, next);
  if powered {
    let note = w.value(s, PropertyKey::Note);
    w.emit(WorldEvent::NotePlayed {
      pos,
      pitch: pitch(note),
    });
  }
}

/// Primes the TNT at `pos` when it is powered (L2168, 5.6.4; R305). The
/// block is removed and `TntPrimed` is emitted, as fire does it. With the
/// TNT-explodes rule off, nothing happens (L1838).
fn tnt_update(w: &mut World, pos: BlockPos) {
  if !is_powered(w, pos) || !w.rules.tnt_explodes {
    return;
  }
  w.put(pos, BlockStateId::AIR);
  w.emit(WorldEvent::TntPrimed { pos });
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind};
  use crate::SetBlockFlags;
  use haiku_content::{CopperStage, MineralKind};

  /// The Redstone Block, a strong source of 15 on every side.
  fn source() -> BlockKind {
    BlockKind::MineralBlock(MineralKind::Redstone)
  }

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  /// Sets the `key` value of the block at `pos` to `v` (R305).
  fn set_value(w: &mut World, pos: BlockPos, key: PropertyKey, v: u8) {
    let s = w.block(pos).expect("loaded");
    let next = w.with(s, key, v);
    w.set_block(pos, next, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// The value of `key` at `pos` (R305).
  fn value(w: &World, pos: BlockPos, key: PropertyKey) -> u8 {
    let s = w.block(pos).expect("loaded");
    w.value(s, key)
  }

  #[test]
  fn r305_pitch_is_2_to_the_power_of_note_over_12() {
    assert!((pitch(0) - 1.0).abs() < 1e-12, "note 0 is the base");
    assert!((pitch(12) - 2.0).abs() < 1e-12, "one octave up");
    assert!((pitch(24) - 4.0).abs() < 1e-12, "two octaves up");
    assert!((pitch(1) - 2_f64.powf(1.0 / 12.0)).abs() < 1e-12, "a step");
  }

  #[test]
  fn r305_a_redstone_lamp_lights_at_once_when_powered() {
    let mut w = flat_world();
    let lamp = BlockPos::new(1, 64, 0);
    put_kind(&mut w, lamp, BlockKind::RedstoneLamp);
    assert_eq!(value(&w, lamp, PropertyKey::Lit), 0, "unlit at first");
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    assert_eq!(value(&w, lamp, PropertyKey::Lit), 1, "lit at once");
  }

  #[test]
  fn r305_the_lamp_goes_off_4_ticks_after_its_power_is_lost() {
    let mut w = flat_world();
    let lamp = BlockPos::new(1, 64, 0);
    let src = BlockPos::new(0, 64, 0);
    put_kind(&mut w, lamp, BlockKind::RedstoneLamp);
    put_kind(&mut w, src, source());
    put_kind(&mut w, src, BlockKind::Air);
    run_ticks(&mut w, 3);
    assert_eq!(value(&w, lamp, PropertyKey::Lit), 1, "still lit at 3");
    run_ticks(&mut w, 1);
    assert_eq!(value(&w, lamp, PropertyKey::Lit), 0, "out at 4 ticks");
  }

  #[test]
  fn r305_a_lamp_powered_again_before_its_tick_stays_lit() {
    let mut w = flat_world();
    let lamp = BlockPos::new(1, 64, 0);
    let src = BlockPos::new(0, 64, 0);
    put_kind(&mut w, lamp, BlockKind::RedstoneLamp);
    put_kind(&mut w, src, source());
    put_kind(&mut w, src, BlockKind::Air);
    run_ticks(&mut w, 2);
    put_kind(&mut w, src, source());
    run_ticks(&mut w, 10);
    let lit = value(&w, lamp, PropertyKey::Lit);
    assert_eq!(lit, 1, "the wait was cancelled");
  }

  #[test]
  fn r305_each_rising_signal_flips_a_copper_bulb_once() {
    let mut w = flat_world();
    let bulb = BlockPos::new(1, 64, 0);
    let src = BlockPos::new(0, 64, 0);
    put_kind(&mut w, bulb, BlockKind::CopperBulb(CopperStage::Unaffected));
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 0, "unlit at first");
    put_kind(&mut w, src, source());
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 1, "one rising signal");
    run_ticks(&mut w, 5);
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 1, "held: no flip");
    put_kind(&mut w, src, BlockKind::Air);
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 1, "a fall flips nothing");
    assert_eq!(value(&w, bulb, PropertyKey::Powered), 0, "powered cleared");
    put_kind(&mut w, src, source());
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 0, "the next rise flips");
  }

  #[test]
  fn r305_a_copper_bulb_reads_its_lit_state_as_an_analog_value() {
    let mut w = flat_world();
    let bulb = BlockPos::new(1, 64, 0);
    put_kind(&mut w, bulb, BlockKind::CopperBulb(CopperStage::Exposed));
    assert_eq!(analog(&w, bulb), Some(0), "unlit reads 0");
    set_value(&mut w, bulb, PropertyKey::Lit, 1);
    assert_eq!(analog(&w, bulb), Some(15), "lit reads 15");
    let stone = BlockPos::new(2, 64, 0);
    put_kind(&mut w, stone, BlockKind::Rock(haiku_content::RockKind::Stone));
    assert_eq!(analog(&w, stone), None, "a stone block has no reading");
    assert_eq!(analog(&w, BlockPos::new(900, 64, 0)), None, "unloaded");
  }

  #[test]
  fn r305_tnt_primes_when_powered() {
    let mut w = flat_world();
    let tnt = BlockPos::new(1, 64, 0);
    put_kind(&mut w, tnt, BlockKind::Tnt);
    w.drain_events();
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    assert_eq!(w.kind_at(tnt), Some(BlockKind::Air), "the TNT is removed");
    let events = w.drain_events();
    assert!(events.contains(&WorldEvent::TntPrimed { pos: tnt }));
  }

  #[test]
  fn r305_tnt_does_not_prime_when_the_tnt_rule_is_off() {
    let mut w = flat_world();
    w.rules.tnt_explodes = false;
    let tnt = BlockPos::new(1, 64, 0);
    put_kind(&mut w, tnt, BlockKind::Tnt);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    assert_eq!(w.kind_at(tnt), Some(BlockKind::Tnt), "still there");
    assert!(w.drain_events().is_empty(), "no event");
  }

  #[test]
  fn r305_a_lamp_behind_a_carrying_cube_lights_through_it() {
    let mut w = flat_world();
    let stone = BlockKind::Rock(haiku_content::RockKind::Stone);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone);
    let lamp = BlockPos::new(2, 64, 0);
    put_kind(&mut w, lamp, BlockKind::RedstoneLamp);
    assert_eq!(value(&w, lamp, PropertyKey::Lit), 1, "the cube carries 15");
    // A plain cube beside the carrying cube takes nothing (R300 rule).
    let plain = BlockPos::new(1, 64, 1);
    put_kind(&mut w, plain, stone);
    assert_eq!(redstone::power_at(&w, plain), 0, "a plain cube is not lit");
  }

  #[test]
  fn r305_tnt_primes_through_a_carrying_cube() {
    let mut w = flat_world();
    let stone = BlockKind::Rock(haiku_content::RockKind::Stone);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone);
    let tnt = BlockPos::new(2, 64, 0);
    put_kind(&mut w, tnt, BlockKind::Tnt);
    let events = w.drain_events();
    assert!(events.contains(&WorldEvent::TntPrimed { pos: tnt }));
  }

  #[test]
  fn r305_a_lamp_behind_a_lamp_goes_out_when_the_source_is_removed() {
    // Spec 5.7.1 (L2124): a full solid block that receives strong power
    // carries it on to the consumers beside it. Removing the source must
    // therefore wake the second lamp, which is beside the carrying first
    // lamp and not beside the source.
    let mut w = flat_world();
    let first = BlockPos::new(1, 64, 0);
    let second = BlockPos::new(2, 64, 0);
    let src = BlockPos::new(0, 64, 0);
    put_kind(&mut w, first, BlockKind::RedstoneLamp);
    put_kind(&mut w, second, BlockKind::RedstoneLamp);
    put_kind(&mut w, src, source());
    assert_eq!(value(&w, second, PropertyKey::Lit), 1, "lit through");
    put_kind(&mut w, src, BlockKind::Air);
    run_ticks(&mut w, 3);
    assert_eq!(value(&w, second, PropertyKey::Lit), 1, "still lit at 3");
    run_ticks(&mut w, 1);
    assert_eq!(value(&w, second, PropertyKey::Lit), 0, "out at 4 ticks");
  }

  #[test]
  fn r305_a_note_block_plays_once_when_it_becomes_powered() {
    let mut w = flat_world();
    let note = BlockPos::new(1, 64, 0);
    let src = BlockPos::new(0, 64, 0);
    put_kind(&mut w, note, BlockKind::NoteBlock);
    w.drain_events();
    put_kind(&mut w, src, source());
    run_ticks(&mut w, 3);
    let played = |events: Vec<WorldEvent>| {
      events
        .iter()
        .filter(|e| matches!(e, WorldEvent::NotePlayed { .. }))
        .count()
    };
    assert_eq!(played(w.drain_events()), 1, "one note on the rising signal");
    put_kind(&mut w, src, BlockKind::Air);
    assert_eq!(played(w.drain_events()), 0, "no note when power is lost");
    put_kind(&mut w, src, source());
    assert_eq!(played(w.drain_events()), 1, "one more on the next rise");
  }

  #[test]
  fn r305_a_note_block_plays_the_pitch_its_state_holds() {
    let mut w = flat_world();
    let note = BlockPos::new(1, 64, 0);
    put_kind(&mut w, note, BlockKind::NoteBlock);
    set_value(&mut w, note, PropertyKey::Note, 12);
    w.drain_events();
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    let events = w.drain_events();
    let played = WorldEvent::NotePlayed {
      pos: note,
      pitch: 2.0,
    };
    assert!(events.contains(&played));
  }

  #[test]
  fn r422_a_rising_signal_lights_a_copper_bulb_of_every_stage_and_wax() {
    for stage in CopperStage::ALL {
      for waxed in [0_u8, 1] {
        let mut w = flat_world();
        let bulb = BlockPos::new(1, 64, 0);
        let src = BlockPos::new(0, 64, 0);
        put_kind(&mut w, bulb, BlockKind::CopperBulb(stage));
        set_value(&mut w, bulb, PropertyKey::Waxed, waxed);
        assert_eq!(value(&w, bulb, PropertyKey::Lit), 0, "{stage:?} unlit");
        put_kind(&mut w, src, source());
        assert_eq!(value(&w, bulb, PropertyKey::Lit), 1, "{stage:?} lit");
        assert_eq!(value(&w, bulb, PropertyKey::Powered), 1, "{stage:?}");
        assert_eq!(analog(&w, bulb), Some(15), "{stage:?} reads 15");
        let wax = value(&w, bulb, PropertyKey::Waxed);
        assert_eq!(wax, waxed, "{stage:?} keeps its wax flag");
      }
    }
  }

  #[test]
  fn r422_a_copper_bulb_with_no_power_never_lights() {
    let mut w = flat_world();
    let bulb = BlockPos::new(1, 64, 0);
    put_kind(&mut w, bulb, BlockKind::CopperBulb(CopperStage::Oxidized));
    run_ticks(&mut w, 10);
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 0, "unlit");
    assert_eq!(value(&w, bulb, PropertyKey::Powered), 0, "unpowered");
    assert_eq!(analog(&w, bulb), Some(0), "reads 0");
    assert_eq!(w.block_light(bulb), Some(0), "emits no light");
  }

  #[test]
  fn r422_a_held_or_lost_signal_leaves_a_lit_bulb_lit() {
    let mut w = flat_world();
    let bulb = BlockPos::new(1, 64, 0);
    let src = BlockPos::new(0, 64, 0);
    put_kind(&mut w, bulb, BlockKind::CopperBulb(CopperStage::Exposed));
    put_kind(&mut w, src, source());
    run_ticks(&mut w, 5);
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 1, "held: still lit");
    put_kind(&mut w, src, BlockKind::Air);
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 1, "lost: still lit");
    assert_eq!(value(&w, bulb, PropertyKey::Powered), 0, "powered clears");
    run_ticks(&mut w, 10);
    assert_eq!(value(&w, bulb, PropertyKey::Lit), 1, "no timer on a bulb");
    assert_eq!(analog(&w, bulb), Some(15), "reads 15 while lit");
  }

  #[test]
  fn r422_each_rising_signal_toggles_every_copper_bulb_kind() {
    for stage in CopperStage::ALL {
      for waxed in [0_u8, 1] {
        let mut w = flat_world();
        let bulb = BlockPos::new(1, 64, 0);
        let src = BlockPos::new(0, 64, 0);
        put_kind(&mut w, bulb, BlockKind::CopperBulb(stage));
        set_value(&mut w, bulb, PropertyKey::Waxed, waxed);
        let mut want: u8 = 0;
        for _ in 0..3 {
          put_kind(&mut w, src, source());
          want = 1 - want;
          let rise = value(&w, bulb, PropertyKey::Lit);
          assert_eq!(rise, want, "{stage:?} rise");
          put_kind(&mut w, src, BlockKind::Air);
          let fall = value(&w, bulb, PropertyKey::Lit);
          assert_eq!(fall, want, "{stage:?} fall");
        }
      }
    }
  }

  #[test]
  fn r422_a_lit_copper_bulb_emits_its_stage_light_only_while_lit() {
    let cases = [
      (CopperStage::Unaffected, 15),
      (CopperStage::Exposed, 12),
      (CopperStage::Weathered, 8),
      (CopperStage::Oxidized, 4),
    ];
    for (stage, light) in cases {
      let mut w = flat_world();
      let bulb = BlockPos::new(1, 64, 0);
      let src = BlockPos::new(0, 64, 0);
      put_kind(&mut w, bulb, BlockKind::CopperBulb(stage));
      assert_eq!(w.block_light(bulb), Some(0), "{stage:?} unlit");
      put_kind(&mut w, src, source());
      assert_eq!(w.block_light(bulb), Some(light), "{stage:?} lit");
      put_kind(&mut w, src, BlockKind::Air);
      assert_eq!(w.block_light(bulb), Some(light), "{stage:?} stays lit");
    }
  }
}
