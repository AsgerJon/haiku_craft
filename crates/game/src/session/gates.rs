//! The wing gates in the session: who is near, the leaves tick by tick, the
//! way through them, and what is heard (R632).
//!
//! `gates_in_range` says where a gate stands and what its place tells it,
//! which for the two of an End ship follows from her look. All else is the
//! same for every gate, wherever it is: `WingGate` says who calls it and
//! `GateMotion` how it moves.
//!
//! THE BLOCKS SAY WHAT RESTS. Its nine blocks are open as soon as a body
//! fits between the leaves and shut when the leaves have met, and nothing
//! else is saved. So a world that is opened in the middle of a movement has
//! a gate that is open or shut, and it goes on from there.
//!
//! OLD SHIPS. A ship that was written before R632 has iron doors in these
//! places. A gate moves only where its nine cells stand, so nothing here
//! touches her, and `ship_scene.rs` opens her doors as before.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_content::{BlockKind, BlockRegistry, BlockStateId, PropertyKey};
use haiku_core::{
  Axis, BlockPos, GateSight, Vec3, GATE_LIGHT_TICKS, GATE_TICKS,
};
use haiku_gen::ShipPlan;
use haiku_player::GameMode;
use haiku_world::SetBlockFlags;

use super::ship_scene::{CASTLE_OPENS, VOICE_REACH};
use super::Session;
use crate::gate_mind::GateMind;
use crate::gate_motion::GateMotion;
use crate::near_ship::NearShip;
use crate::ship_look::ShipLook;
use crate::wing_gate::WingGate;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What is heard as a gate opens, each sound with its pitch: stone on stone,
/// low, and a note of a bell (APPROX, R632).
const OPENS: [(Sound, f32); 2] =
  [(Sound::GateMoves, 0.6), (Sound::GateNote, 0.75)];

/// The same as it shuts: the stone, and the note a fifth below that of the
/// opening (APPROX, R632).
const SHUTS: [(Sound, f32); 2] =
  [(Sound::GateMoves, 0.55), (Sound::GateNote, 0.5)];

/// The tick of the awakening at which the light begins to run over the gates
/// of the castle, so that it is there as they part (APPROX, R632).
const LIGHT_FROM: u32 = CASTLE_OPENS - GATE_LIGHT_TICKS;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The gates that stand in range, each by its middle cell with how far it
/// is. Runtime only.
pub(super) type Gates = Vec<(BlockPos, GateMotion)>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: moves every wing gate in range by one tick, makes its blocks
  /// agree, and plays it as it begins to open or to shut (R632).
  ///
  /// It runs before anybody moves, so whoever is in a gate at the end of a
  /// tick holds it open in the next one. Behind the loading screen every
  /// gate rests as its blocks say, and nothing is heard.
  pub(super) fn tick_gates(&mut self) {
    let before = std::mem::take(&mut self.gates);
    if self.curtain {
      return;
    }
    for gate in self.gates_in_range() {
      let Some((open, lit)) = self.standing_gate(&gate) else {
        continue;
      };
      let known = before.iter().find(|(heart, _)| *heart == gate.heart);
      let mut motion = match known {
        Some((_, motion)) => *motion,
        None => GateMotion::resting(open, lit),
      };
      let (called, held) = (self.calls(&gate), self.holds(&gate));
      let heard = motion.step(gate.mind, called, held);
      self.write_gate(&gate, motion.is_free(), motion.is_lit());
      self.gates.push((gate.heart, motion));
      if let Some(opens) = heard {
        self.play_gate(&gate, opens);
      }
    }
  }

  /// The wing gates that a frame draws on their way. Any other one rests, as
  /// its blocks say (R632).
  pub fn gate_sights(&self) -> Vec<GateSight> {
    let gates = self.gates.iter();
    gates
      .filter_map(|(heart, motion)| motion.sight(*heart))
      .collect()
  }

  /// The places in range that have a wing gate, each with what it is told in
  /// this tick. A gate in another place than aboard a ship is added here.
  fn gates_in_range(&self) -> Vec<WingGate> {
    let shown = self.fleet.near.iter().filter(|near| near.shown);
    shown.flat_map(|near| self.ship_gates(near)).collect()
  }

  /// The two gates of the castle of `near`. They sleep and wake with her,
  /// and stay awake at the quay.
  ///
  /// When she has gone home while he is on her bow, by a command or after a
  /// crash, gates that were awake stay so until he leaves it: the bow has no
  /// other way back (APPROX, R632). Everywhere else aboard he gets on by the
  /// hatch, and her gates sleep with her.
  fn ship_gates(&self, near: &NearShip) -> [WingGate; 2] {
    let mind = match self.look_of(near) {
      ShipLook::Asleep if self.is_on_bow(near) => GateMind::Unchanged,
      look => ship_mind(look),
    };
    near
      .ship
      .wing_gates()
      .map(|(heart, along)| WingGate { heart, along, mind })
  }

  /// Whether the player is on the bow of `near`, before the forward wall of
  /// her castle, or in the gate of that wall. The garden, which lies under
  /// the bow, is no part of it.
  fn is_on_bow(&self, near: &NearShip) -> bool {
    let [wall, heart, _] = ShipPlan::WING_GATES[1];
    let him = BlockPos::containing(self.player.body.aabb().center());
    let cell = near.ship.plan_cell(him);
    cell.is_some_and(|[x, y, _]| x >= wall && y >= heart - 1)
  }

  /// Whether the gate `gate` is open and whether it shines, as its middle
  /// block says. `None` when not all of its nine cells are in chunks that
  /// are `Full` and hold it: there is no gate to move then.
  fn standing_gate(&self, gate: &WingGate) -> Option<(bool, bool)> {
    let blocks = &self.world.content().blocks;
    let mut heart = None;
    for (number, at) in (0..9).zip(gate.cells()) {
      if !self.is_full(at.chunk()) {
        return None;
      }
      let state = self.world.block(at)?;
      if self.gate_cell(gate.along, number) != at_rest(blocks, state)? {
        return None;
      }
      if at == gate.heart {
        heart = Some(state);
      }
    }
    let heart = heart.expect("the middle cell is one of the nine");
    let is = |key: PropertyKey| blocks.value(heart, key) == Some(1);
    Some((is(PropertyKey::Open), is(PropertyKey::Lit)))
  }

  /// Whether `state`, which a plan has for the loaded cell `at`, is a cell
  /// of a gate that stands there already, open or shut, awake or dull. It
  /// moves by itself, and never on anybody, so `ship rebuild` leaves it.
  pub(super) fn keeps_gate(
    &self,
    at: BlockPos,
    state: BlockStateId,
  ) -> bool {
    let blocks = &self.world.content().blocks;
    let there = self.world.block(at);
    let planned = at_rest(blocks, state);
    planned.is_some()
      && planned == there.and_then(|there| at_rest(blocks, there))
  }

  /// The block of the cell `number` of a gate that runs along `along`, shut
  /// and dull.
  fn gate_cell(&self, along: Axis, number: u8) -> BlockStateId {
    let blocks = &self.world.content().blocks;
    let gate = blocks.default_state(BlockKind::WingGate);
    let axis = u8::from(along == Axis::Z);
    [
      (PropertyKey::HorizontalAxis, axis),
      (PropertyKey::GateCell, number),
      (PropertyKey::Open, 0),
      (PropertyKey::Lit, 0),
    ]
    .into_iter()
    .fold(gate, |state, (key, v)| blocks.with_value(state, key, v))
  }

  /// Gives those of the nine blocks of `gate` that are not so yet the state
  /// of a gate that is `open`, or shut, and `lit`, or dull.
  ///
  /// They are written without any work round them: a gate lets all light
  /// through and gives none in every state, and nothing beside it hangs on
  /// it.
  ///
  /// # Panics
  ///
  /// When a cell refuses its block, which `standing_gate` rules out.
  fn write_gate(&mut self, gate: &WingGate, open: bool, lit: bool) {
    let blocks = &self.world.content().blocks;
    for (number, at) in (0..9).zip(gate.cells()) {
      let rest = self.gate_cell(gate.along, number);
      let state =
        blocks.with_value(rest, PropertyKey::Open, u8::from(open));
      let state = blocks.with_value(state, PropertyKey::Lit, u8::from(lit));
      if self.world.block(at) != Some(state) {
        self
          .world
          .set_block(at, state, SetBlockFlags::RAW)
          .unwrap_or_else(|e| panic!("a cell of a gate {at:?}: {e:?}"));
      }
    }
  }

  /// Whether the player calls the gate `gate`: he lives and is no spectator,
  /// and he is near it or flies up to it (`WingGate::is_called_by`).
  ///
  /// Only for one who flies does his way count. On foot the leaves are out
  /// of his way in time, and a jump on the deck under or over the gate must
  /// not open it.
  ///
  /// He may be in another space than the gate. Who flies up to a ship under
  /// way is in the land until he is 4 blocks from her hull, too near for the
  /// gate in her bow to be open in time. So his place and his way are taken
  /// over into the space of the gate, with the way of the ship in them.
  fn calls(&self, gate: &WingGate) -> bool {
    let player = &self.player;
    if player.dead || player.game_mode == GameMode::Spectator {
      return false;
    }
    let own = self.eye_drift();
    let there = self.fleet.drift_of(gate.heart.center());
    let body = &player.body;
    let flies = player.is_gliding() || player.abilities.flying;
    let way = if flies {
      body.pos - body.prev_pos + own.speed() - there.speed()
    } else {
      Vec3::ZERO
    };
    gate.is_called_by(&body.aabb().offset(own.now - there.now), way)
  }

  /// Whether a body is in the gate `gate`: the player, unless he goes
  /// through all blocks, a creature, or a thing.
  fn holds(&self, gate: &WingGate) -> bool {
    let room = gate.room();
    let player = &self.player;
    let stands = player.game_mode != GameMode::Spectator
      && player.body.aabb().intersects(&room);
    stands || self.entities.occupied(room)
  }

  /// Plays the gate `gate` as it begins to open, or to shut, from its middle
  /// (R632).
  ///
  /// As it parts by itself at the end of the awakening he may be anywhere
  /// aboard, at the loom 15 blocks away. Then he hears it from its side as
  /// from `VOICE_REACH` blocks at the most, like the other voices of the
  /// ship.
  fn play_gate(&mut self, gate: &WingGate, opens: bool) {
    let at = gate.heart.center();
    let his = self.aboard();
    let aboard =
      his.is_some() && his == self.fleet.aboard(at).map(NearShip::id);
    let place = if gate.mind == GateMind::Parting && aboard {
      VoicePlace::Toward(at, VOICE_REACH)
    } else {
      VoicePlace::At(at)
    };
    let voices = if opens { OPENS } else { SHUTS };
    for (sound, pitch) in voices {
      self.sound_count += 1;
      let count = self.sound_count;
      self.audio.play_sound_at(sound, count, pitch, place);
    }
  }
}

/// What the gates of a ship with this look are told.
fn ship_mind(look: ShipLook) -> GateMind {
  match look {
    ShipLook::Asleep => GateMind::Asleep,
    ShipLook::Awake | ShipLook::Docked => GateMind::Awake,
    ShipLook::Waking(tick) => match tick.checked_sub(LIGHT_FROM) {
      None => GateMind::Asleep,
      Some(ticks) if ticks < GATE_LIGHT_TICKS => GateMind::Waking(ticks),
      Some(ticks) if ticks < GATE_LIGHT_TICKS + GATE_TICKS => {
        GateMind::Parting
      }
      Some(_) => GateMind::Awake,
    },
  }
}

/// `state`, a cell of a wing gate, shut and dull; `None` for any other
/// block.
fn at_rest(
  blocks: &BlockRegistry,
  state: BlockStateId,
) -> Option<BlockStateId> {
  if blocks.kind_of(state) != BlockKind::WingGate {
    return None;
  }
  let shut = blocks.with_value(state, PropertyKey::Open, 0);
  Some(blocks.with_value(shut, PropertyKey::Lit, 0))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::{Content, ItemKind, RockKind};
  use haiku_core::{gate_cells, DimensionId, Drift, GATE_LINGER};
  use haiku_gen::GreatShip;
  use haiku_items::ItemStack;
  use haiku_player::PlayerInput;
  use haiku_save::{Voyage, VoyageStage, CLOCK_PER_TICK};
  use haiku_world::{Chunk, ChunkStatus};

  use super::super::ship_cmd::yaw_to;
  use super::super::stronghold_fixture::{
    aboard, dock_point, open, reopen, run, scratch, stand, step_to,
  };
  use super::*;
  use crate::chunk_budget::ChunkBudget;
  use crate::command::Command;

  /// A place of the plan on the open deck, far from both gates.
  const FAR: [f64; 3] = [60.0, 21.0, 16.5];

  /// A place 3 blocks before the gate in the after wall of the castle.
  const NEAR: [f64; 3] = [97.0, 21.0, 16.5];

  /// The middle of that gate, at its floor.
  const IN_IT: [f64; 3] = [100.5, 21.0, 16.5];

  /// Sets the loaded cell `at`.
  fn put(session: &mut Session, at: BlockPos, state: BlockStateId) {
    session
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the docks are loaded");
  }

  /// A session in the End on a new world under `dir`, in which no tick has
  /// run, and the ship nearest to the origin. Her docks are `Full` and empty
  /// but for her two gates, which sleep, and the player is at `FAR`.
  fn castle(dir: &Path) -> (Session, GreatShip) {
    let mut session = open(dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let ship = session
      .generator
      .great_ship_nearest(0, 0, &[])
      .expect("a ship within reach");
    session.level.end.sites.push((ship.id(), true));
    let heights = session.world.dimension.heights;
    for pos in ship.chunks().positions() {
      let mut chunk = Chunk::new(pos, heights);
      chunk.status = ChunkStatus::Full;
      session.world.insert_chunk(chunk);
    }
    for (heart, along) in ship.wing_gates() {
      for (number, at) in (0..9).zip(gate_cells(heart, along)) {
        let state = session.gate_cell(along, number);
        put(&mut session, at, state);
      }
    }
    place(&mut session, dock_point(&ship, FAR));
    (session, ship)
  }

  /// Sets the player down at `feet`, and has the fleet look who is near.
  fn place(session: &mut Session, feet: Vec3) {
    stand(session, feet);
    let reach = session.load_radius();
    let end = &session.level.end;
    session.fleet.gather(&session.generator, end, feet, reach);
  }

  /// Makes the voyage that of `ship`, `ticks` ticks into `stage`.
  fn set_voyage(
    session: &mut Session,
    ship: &GreatShip,
    stage: VoyageStage,
    ticks: u32,
  ) {
    session.level.end.voyage = Some(Voyage {
      ship: ship.id(),
      stage,
      clock: ticks * CLOCK_PER_TICK,
    });
    session.fleet.settle(&session.level.end);
  }

  /// Ends the voyage, as `ship home` and leaving the End do.
  fn go_home(session: &mut Session) {
    session.level.end.voyage = None;
    session.fleet.settle(&session.level.end);
  }

  /// The gate `which` of `ship`, 0 in the after wall and 1 in the forward
  /// one, when it is awake.
  fn gate_of(ship: &GreatShip, which: usize) -> WingGate {
    let (heart, along) = ship.wing_gates()[which];
    let mind = GateMind::Awake;
    WingGate { heart, along, mind }
  }

  /// Whether that gate is open and whether it shines. Its nine blocks must
  /// all say the same.
  fn state(
    session: &Session,
    ship: &GreatShip,
    which: usize,
  ) -> (bool, bool) {
    let gate = gate_of(ship, which);
    let said = session.standing_gate(&gate).expect("the gate stands");
    let blocks = &Content::get().blocks;
    for at in gate.cells() {
      let state = session.world.block(at).expect("it is loaded");
      let is = |key: PropertyKey| blocks.value(state, key) == Some(1);
      let own = (is(PropertyKey::Open), is(PropertyKey::Lit));
      assert_eq!(own, said, "{at:?} of the gate {which}");
    }
    said
  }

  /// Moves the gates of `session` by `ticks` ticks.
  fn ticks(session: &mut Session, ticks: u32) {
    for _ in 0..ticks {
      session.tick_gates();
    }
  }

  #[test]
  fn r632_a_ship_that_sleeps_opens_her_gates_for_nobody() {
    let (mut session, ship) = castle(&scratch("r632_asleep"));
    place(&mut session, dock_point(&ship, NEAR));
    for waking in [None, Some(0), Some(100), Some(LIGHT_FROM)] {
      if let Some(tick) = waking {
        set_voyage(&mut session, &ship, VoyageStage::Waking, tick);
      }
      for _ in 0..60 {
        ticks(&mut session, 1);
        let now = state(&session, &ship, 0);
        assert_eq!(now, (false, false), "{waking:?}");
        assert!(session.gate_sights().is_empty(), "{waking:?}");
      }
    }
    assert_eq!(session.sound_count, 0);
  }

  #[test]
  fn r632_in_the_awakening_the_light_runs_and_the_gates_part_at_240() {
    let (mut session, ship) = castle(&scratch("r632_awakening"));
    // He stands at the loom, as he does when it takes his fruit.
    place(&mut session, dock_point(&ship, [107.0, 34.0, 16.5]));
    for tick in 0..=330 {
      set_voyage(&mut session, &ship, VoyageStage::Waking, tick);
      ticks(&mut session, 1);
      let sights = session.gate_sights();
      let runs = (LIGHT_FROM + 1..=CASTLE_OPENS).contains(&tick);
      assert_eq!(runs, sights.iter().any(|s| s.light.is_some()), "{tick}");
      if runs {
        assert_eq!(sights.len(), 2, "both at once, tick {tick}");
      }
      // Each is heard once as it parts, a stone and a bell, and once as it
      // shuts, 40 ticks after the last one that it parts by itself in.
      let heard = match tick {
        0..=239 => 0,
        240..=290 => 4,
        _ => 8,
      };
      assert_eq!(session.sound_count, heard, "tick {tick}");
      let open = (243..=301).contains(&tick);
      for which in 0..2 {
        let now = state(&session, &ship, which);
        assert_eq!(now, (open, tick >= CASTLE_OPENS), "tick {tick}");
      }
    }
  }

  #[test]
  fn r632_awake_a_gate_opens_from_both_sides_and_shuts_again() {
    let (mut session, ship) = castle(&scratch("r632_both"));
    for stage in [VoyageStage::Sailing, VoyageStage::Docked] {
      set_voyage(&mut session, &ship, stage, 0);
      ticks(&mut session, 1);
      // Whatever it missed of the awakening, it is awake at once.
      assert_eq!(state(&session, &ship, 0), (false, true));
      assert!(session.gate_sights().is_empty(), "{stage:?}");
      for (x, which) in [(97.0, 0), (104.0, 0), (143.0, 1), (150.0, 1)] {
        let what = format!("from {x}, {stage:?}");
        let before = session.sound_count;
        place(&mut session, dock_point(&ship, [x, 21.0, 16.5]));
        for tick in 1..=GATE_TICKS {
          ticks(&mut session, 1);
          let now = state(&session, &ship, which);
          assert_eq!(now, (tick >= 4, true), "{what}, tick {tick}");
          let other = state(&session, &ship, 1 - which);
          assert_eq!(other, (false, true), "{what}: nobody is there");
          // The frame has it where its blocks lie, so it goes with the ship.
          let sights = session.gate_sights();
          assert_eq!(sights.len(), 1, "{what}");
          assert_eq!(sights[0].at, ship.wing_gates()[which].0);
          let way = tick as f32 / GATE_TICKS as f32;
          assert_eq!(sights[0].way.1, way, "{what}");
        }
        assert_eq!(session.sound_count, before + 2, "{what}");
        place(&mut session, dock_point(&ship, FAR));
        for _ in 2..GATE_LINGER + GATE_TICKS {
          ticks(&mut session, 1);
          assert_eq!(state(&session, &ship, which), (true, true), "{what}");
        }
        ticks(&mut session, 1);
        assert_eq!(state(&session, &ship, which), (false, true), "{what}");
        assert_eq!(session.sound_count, before + 4, "{what}: it shuts");
      }
    }
  }

  #[test]
  fn r632_whoever_stands_in_a_gate_holds_it_open() {
    let (mut session, ship) = castle(&scratch("r632_held"));
    let middle = dock_point(&ship, IN_IT);
    set_voyage(&mut session, &ship, VoyageStage::Sailing, 0);
    place(&mut session, middle);
    ticks(&mut session, GATE_TICKS);
    assert_eq!(state(&session, &ship, 0), (true, true));
    // Also when she is told to sleep, and until he has left it.
    set_voyage(&mut session, &ship, VoyageStage::Waking, 0);
    for _ in 0..100 {
      ticks(&mut session, 1);
      assert_eq!(state(&session, &ship, 0), (true, true));
    }
    place(&mut session, dock_point(&ship, FAR));
    ticks(&mut session, GATE_TICKS);
    assert_eq!(state(&session, &ship, 0), (false, false));
    // A thing does as he does.
    set_voyage(&mut session, &ship, VoyageStage::Sailing, 0);
    place(&mut session, middle);
    ticks(&mut session, GATE_TICKS);
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    let stick = session.entities.throw_item(stick, middle, Vec3::ZERO, None);
    place(&mut session, dock_point(&ship, FAR));
    for _ in 0..200 {
      ticks(&mut session, 1);
      assert_eq!(state(&session, &ship, 0), (true, true));
    }
    session.entities.remove(stick).expect("it lies there");
    ticks(&mut session, GATE_LINGER + GATE_TICKS);
    assert_eq!(state(&session, &ship, 0), (false, true));
    // One who goes through all blocks opens nothing.
    session.player.set_game_mode(GameMode::Spectator);
    place(&mut session, middle);
    ticks(&mut session, GATE_TICKS);
    assert_eq!(state(&session, &ship, 0), (false, true));
  }

  #[test]
  fn r632_a_ship_that_goes_home_keeps_her_gates_for_one_on_the_bow() {
    let (mut session, ship) = castle(&scratch("r632_home"));
    set_voyage(&mut session, &ship, VoyageStage::Docked, 0);
    place(&mut session, dock_point(&ship, [150.0, 21.0, 16.5]));
    ticks(&mut session, 1);
    go_home(&mut session);
    ticks(&mut session, GATE_TICKS);
    assert_eq!(state(&session, &ship, 1), (true, true), "he can come back");
    // Ashore, at the place where he meets her pier.
    let mooring = ship.mooring().center();
    place(&mut session, mooring);
    assert_eq!(session.aboard(), None);
    ticks(&mut session, GATE_TICKS);
    for which in 0..2 {
      assert_eq!(state(&session, &ship, which), (false, false));
    }
  }

  #[test]
  fn r632_a_ship_that_goes_home_sleeps_whole_for_one_who_is_not_there() {
    let (mut session, ship) = castle(&scratch("r632_home_aft"));
    // Before the after gate, which is open then, and in the garden under
    // the bow.
    for plan in [NEAR, [150.0, 15.0, 16.5]] {
      set_voyage(&mut session, &ship, VoyageStage::Docked, 0);
      place(&mut session, dock_point(&ship, plan));
      ticks(&mut session, GATE_TICKS);
      let open = plan == NEAR;
      assert_eq!(state(&session, &ship, 0), (open, true), "{plan:?}");
      go_home(&mut session);
      ticks(&mut session, GATE_TICKS);
      for _ in 0..60 {
        for which in 0..2 {
          let now = state(&session, &ship, which);
          assert_eq!(now, (false, false), "{plan:?}, the gate {which}");
        }
        ticks(&mut session, 1);
      }
    }
    // He leaves the End from the quay, and her blocks are saved awake. As he
    // comes back by a command he is aboard before a tick has seen her.
    set_voyage(&mut session, &ship, VoyageStage::Docked, 0);
    ticks(&mut session, 1);
    assert_eq!(state(&session, &ship, 0), (false, true));
    go_home(&mut session);
    session.gates.clear();
    place(&mut session, dock_point(&ship, NEAR));
    ticks(&mut session, 1);
    for which in 0..2 {
      assert_eq!(state(&session, &ship, which), (false, false));
    }
  }

  #[test]
  fn r632_on_foot_nothing_but_the_distance_calls_a_gate() {
    let (mut session, ship) = castle(&scratch("r632_on_foot"));
    set_voyage(&mut session, &ship, VoyageStage::Sailing, 0);
    let (gate, ahead) = (gate_of(&ship, 0), step_to(ship.heading()));
    let up = Vec3::new(0.0, 1.0, 0.0);
    for (plan, way, wanted, what) in [
      ([100.5, 15.42, 16.5], up * 0.42, false, "a jump right under it"),
      ([102.5, 27.2, 16.5], up * -0.4, false, "the end of a jump over it"),
      ([95.5, 21.0, 16.5], ahead * 0.28, false, "a run, 4.2 blocks off"),
      ([95.8, 21.0, 16.5], ahead * 0.28, true, "a run, 3.9 blocks off"),
    ] {
      let feet = dock_point(&ship, plan);
      let player = &mut session.player;
      player.body.pos = feet;
      player.body.prev_pos = feet - way;
      player.abilities.flying = false;
      assert_eq!(session.calls(&gate), wanted, "{what}");
      // One who flies up to it calls it from farther off.
      session.player.abilities.flying = true;
      assert!(session.calls(&gate), "{what}, with wings");
    }
  }

  #[test]
  fn r632_a_glider_from_the_land_calls_the_gate_of_a_ship_under_way() {
    let (mut session, ship) = castle(&scratch("r632_glider"));
    set_voyage(&mut session, &ship, VoyageStage::Sailing, 0);
    // She makes 1.5 blocks a tick, and he is 11 blocks before her bow.
    let ahead = step_to(ship.heading());
    let now = Drift::MOORED.now + ahead * 300.0;
    let speed = ahead * 1.5;
    let mut ships = session.fleet.near.iter_mut();
    let near = ships.find(|near| near.id() == ship.id());
    near.expect("she is in range").drift = Drift {
      prev: now - speed,
      now,
    };
    let place = dock_point(&ship, [171.0, 21.5, 16.5]) + now;
    session.player.abilities.flying = true;
    for (way, wanted) in [(-1.7, true), (0.0, false), (1.7, false)] {
      let body = &mut session.player.body;
      body.pos = place;
      body.prev_pos = place - speed - ahead * way;
      assert!(!session.in_docks(), "he is in the land");
      let called = session.calls(&gate_of(&ship, 1));
      assert_eq!(called, wanted, "{way} a tick as she sees him");
      assert!(!session.calls(&gate_of(&ship, 0)), "it lies too far aft");
    }
  }

  #[test]
  fn r632_a_world_that_is_closed_on_the_way_opens_with_a_gate_at_rest() {
    let (waking, docked) = (VoyageStage::Waking, VoyageStage::Docked);
    for (tag, stage, moves, want) in [
      ("dull", waking, 5, (false, false)),
      ("shut", docked, 2, (false, true)),
      ("open", docked, 6, (true, true)),
    ] {
      let dir = scratch(&format!("r632_save_{tag}"));
      let (mut session, ship) = castle(&dir);
      set_voyage(&mut session, &ship, stage, 0);
      let feet = dock_point(&ship, NEAR);
      place(&mut session, feet);
      ticks(&mut session, moves);
      assert_eq!(state(&session, &ship, 0), want, "{tag}");
      session.close().expect("the world is saved");
      let mut again = reopen(&dir);
      for at in gate_of(&ship, 0).cells() {
        again
          .fill_missing(at.chunk(), 0, &mut ChunkBudget::unlimited())
          .expect("the chunk of the gate reads");
      }
      assert_eq!(state(&again, &ship, 0), want, "{tag}, opened again");
      // It goes on from there: a shut one begins to open for him anew.
      place(&mut again, feet);
      ticks(&mut again, 1);
      let way = again.gate_sights().first().map(|sight| sight.way);
      let first = (0.0, 1.0 / GATE_TICKS as f32);
      assert_eq!(way, (tag == "shut").then_some(first), "{tag}");
      again.close().expect("closes");
    }
  }

  #[test]
  fn r632_ship_rebuild_gives_an_old_ship_gates_and_he_walks_through() {
    let dir = scratch("r632_rebuild");
    let (mut session, ship) = aboard(&dir, [94, 21, 16]);
    let c = Content::get();
    let door = c.blocks.default_state(BlockKind::IronDoor);
    let rock = BlockKind::Rock(RockKind::PurpurBlock);
    let purpur = c.blocks.default_state(rock);
    // A ship as she was written before: doors of two rows, and wall.
    for (heart, along) in ship.wing_gates() {
      for at in gate_cells(heart, along) {
        let old = if at.y > heart.y { purpur } else { door };
        put(&mut session, at, old);
      }
    }
    run(&mut session, 25);
    assert!(session.gates.is_empty(), "she has no gate to move");
    let rebuild = |session: &mut Session| {
      let command = Command::parse("ship rebuild", c).expect("a command");
      command.execute(session).expect("she is loaded");
    };
    rebuild(&mut session);
    let floor = f64::from(ship.mooring().y);
    for which in 0..2 {
      assert_eq!(state(&session, &ship, which), (false, false));
    }
    run(&mut session, 25);
    assert_eq!(state(&session, &ship, 0), (false, false), "she sleeps");
    // At the quay her new gates are awake at once.
    set_voyage(&mut session, &ship, VoyageStage::Docked, 0);
    run(&mut session, 1);
    assert_eq!(state(&session, &ship, 0), (false, true));
    // He walks forward and never stops: up to it, through it and on.
    let row = |session: &Session| {
      let from = dock_point(&ship, [0.0, 21.0, 16.5]);
      (session.player.body.pos - from).dot(step_to(ship.heading()))
    };
    let on = PlayerInput {
      forward: 1.0,
      yaw: yaw_to(ship.heading()),
      ..PlayerInput::default()
    };
    let mut last = row(&session);
    for tick in 0..80 {
      session.tick(&on).expect("ticks");
      let now = row(&session);
      let feet = session.player.body.pos;
      assert!((feet.y - floor).abs() < 1e-6, "tick {tick}: {feet:?}");
      assert!(tick < 5 || now - last > 0.1, "tick {tick}: held at {now}");
      last = now;
    }
    assert!(last > 106.0, "he got to {last}");
    run(&mut session, GATE_LINGER + GATE_TICKS);
    assert_eq!(state(&session, &ship, 0), (false, true), "behind him");
    // A gate that stands is left alone, and he who is in it with it.
    let middle = dock_point(&ship, IN_IT);
    stand(&mut session, middle);
    run(&mut session, GATE_TICKS);
    assert_eq!(state(&session, &ship, 0), (true, true));
    rebuild(&mut session);
    assert_eq!(state(&session, &ship, 0), (true, true));
    session.close().expect("closes");
  }
}
