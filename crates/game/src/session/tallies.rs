//! The gates before the challenge rooms in the session: which rule holds for
//! each, its blocks, what is seen and heard of it, and what it says to a
//! hand (docs/challenge_gates_design.md, 7; R697).
//!
//! Each part knows one thing. `TallyGate` is a gate of the plan and who is
//! near it, `TallyMotion` how it moves and wakes, `TallyVoice` how it
//! sounds, and `TallyTold` the rule. Here they come together, once in a tick
//! and before anybody moves, so whoever is in a gate at the end of a tick
//! holds it open in the next one.
//!
//! THE BLOCKS SAY WHAT RESTS. The twelve cells are open while a body may
//! pass and solid at any other time, and nothing else is saved. So a world
//! that is opened in the middle of a movement has a gate that is open or
//! shut, and it goes on from there. The block pass (`wards.rs`) sets the
//! gates where none stand yet, and shuts those of a running fight. What it
//! finds open otherwise it leaves open.
//!
//! WHICH GATES. Those of the level he is on, six of them; the way out of the
//! last arena of the level above, which he sees from his hall through a
//! door; and of the others what still moves or is awake.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use haiku_audio::VoicePlace;
use haiku_content::PropertyKey;
use haiku_core::{
  tally_of, Aabb, BlockPos, TallySight, Vec3, TALLY_FAR, TALLY_HEIGHT,
  TALLY_LEVELS, TALLY_LINGER, TALLY_SAYS, TALLY_WHOLE,
};
use haiku_gen::CellBox;
use haiku_player::GameMode;
use haiku_save::STRONGHOLD_ARENAS;
use haiku_world::SetBlockFlags;

use super::Session;
use crate::stronghold_cells::StrongholdCells;
use crate::tally_gate::TallyGate;
use crate::tally_motion::TallyMotion;
use crate::tally_news::TallyNews;
use crate::tally_told::TallyTold;
use crate::tally_voice::TallyVoice;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What each gate says to a hand while a fight bars it (APPROX, our own
/// words, R697), in the manner of a wing gate: "It has no handle. It is
/// waiting for a light."
const LINES: [&str; TALLY_LEVELS] = [
  "It is one plank and one nail. It holds.",
  "The bar lies in its irons. Finish what you began.",
  "The champion's sword is in the bolt.",
  "The guard looks past you, at what stands behind you.",
  "The fifth stroke is not yours yet.",
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Site, level and arena, as `Fight::key` has them.
type ArenaKey = (u32, u8, u8);

/// What the gates need from tick to tick (R697). Runtime only: a gate that
/// is not here rests as its blocks say.
#[derive(Debug, Default)]
pub(super) struct TallyWatch {
  /// The gates that are looked at, each with how it moves.
  gates: Vec<(TallyGate, TallyMotion)>,
  /// The level that he is on, whose gates are drawn, 0 before the first one.
  level: u8,
  /// The arena in which a fight has ended since the last tick, and whether
  /// he has won.
  over: Option<(ArenaKey, bool)>,
  /// The arena that he has won and not left since.
  won: Option<ArenaKey>,
  /// The arena in which he has lost, and the ticks for which its gates still
  /// stay open.
  lost: Option<(ArenaKey, u32)>,
  /// The game time at which a gate last answered to a hand.
  said: Option<u64>,
  /// Whether the clips of the gates were asked for.
  readied: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyWatch {
  /// Notes that the fight of `key` has ended, and whether he has `won`. The
  /// gates of the arena hear of it in the next tick.
  pub(super) fn note_end(&mut self, key: ArenaKey, won: bool) {
    self.over = Some((key, won));
  }

  /// Takes what was noted of an end, `here` being the arena he stands in: a
  /// win counts for as long as he has not left it, and a loss for
  /// `TALLY_LINGER` ticks.
  fn take_end(
    &mut self,
    here: Option<ArenaKey>,
  ) -> Option<(ArenaKey, bool)> {
    let over = self.over.take();
    self.lost = self
      .lost
      .map(|(key, left)| (key, left - 1))
      .filter(|(_, left)| *left > 0);
    match over {
      Some((key, true)) => self.won = Some(key),
      Some((key, false)) => self.lost = Some((key, TALLY_LINGER - 1)),
      None => {}
    }
    if self.won != here {
      self.won = None;
    }
    over
  }
}

// The tick.
impl Session {
  /// Tick step after `tick_stronghold_blocks`: moves the gates before the
  /// challenge rooms by one tick, makes their blocks agree, and plays them
  /// (R697).
  ///
  /// Of two gates that move because of a fight only the one nearer to him is
  /// heard. Behind the loading screen every gate rests as its blocks say,
  /// and nothing is heard. The clips of the gates are decoded when he first
  /// comes into a stronghold, also behind it (`Audio::ready_tallies`).
  pub(super) fn tick_tallies(&mut self) {
    let before = std::mem::take(&mut self.tallies.gates);
    let here = self.arena_here();
    let over = self.tallies.take_end(here);
    let Some(cells) = self.gated_cells() else {
      return;
    };
    if !self.tallies.readied && self.stronghold_index().is_some() {
      self.tallies.readied = true;
      self.audio.ready_tallies();
    }
    let gates = cells.tallies();
    let level = self.level_by_gates(gates);
    self.tallies.level = level;
    for gate in gates {
      let known = before.iter().find(|(old, _)| old.foot == gate.foot);
      let goes_on = known.is_some_and(|(_, motion)| !motion.is_asleep());
      if !goes_on && !is_looked_at(gate, level) {
        continue;
      }
      let Some(open) = self.standing_tally(gate) else {
        continue;
      };
      let rests = TallyMotion::resting(gate.level(), open);
      if self.curtain {
        self.tallies.gates.push((*gate, rests));
        continue;
      }
      let mut motion = known.map_or(rests, |(_, motion)| *motion);
      let over = over.filter(|(key, _)| *key == gate.key);
      let news = self.news_of(gate, over.map(|(_, won)| won));
      let heard = motion.step(news);
      self.write_tally(gate, motion.is_free());
      self.tallies.gates.push((*gate, motion));
      // He may have left the arena before its gates are open the whole way.
      let of_fight =
        news.told.is_of_fight() || over.is_some() || motion.is_lifted();
      if !of_fight || self.is_nearer(gate, gates) {
        self.play_tally(gate, &heard);
      }
    }
  }

  /// The cells of the stronghold near him, whose gates are looked at. `None`
  /// where none is near, and by a sanctuary, which has no gates.
  fn gated_cells(&self) -> Option<Arc<StrongholdCells>> {
    let (site, _) = self.stronghold.near_plan()?;
    self.sync.cells_of(site.index)
  }

  /// The level that he is on: that of the part of the plan in which he is,
  /// and in a part of no level, as on the stair of the Well, that of the
  /// gate among `gates` that is nearest to him in height.
  ///
  /// # Panics
  ///
  /// When `gates` is empty, which no stronghold has.
  fn level_by_gates(&self, gates: &[TallyGate]) -> u8 {
    let place = self.stronghold_place().map(|place| place.level);
    if let Some(level) = place.filter(|level| *level > 0) {
      return level;
    }
    let feet = self.player.body.pos.y;
    let off = |gate: &TallyGate| (f64::from(gate.foot.y) - feet).abs();
    let nearest = gates.iter().min_by(|a, b| off(a).total_cmp(&off(b)));
    nearest.expect("a stronghold has gates").level()
  }

  /// Whether the gate `gate` is open, as its blocks say. `None` when not all
  /// of its twelve cells are in chunks that are `Full` and hold it: there is
  /// no gate to move then.
  ///
  /// One that is open in a part of its cells is open: the pass has set it
  /// round a body.
  fn standing_tally(&self, gate: &TallyGate) -> Option<bool> {
    let states = gate.blocks(false).into_iter().zip(gate.blocks(true));
    let mut is_open = false;
    for (at, (shut, open)) in gate.cells().into_iter().zip(states) {
      if !self.is_full(at.chunk()) {
        return None;
      }
      let state = self.world.block(at)?;
      if state != shut && state != open {
        return None;
      }
      is_open |= state == open;
    }
    Some(is_open)
  }

  /// Gives those of the twelve blocks of `gate` that are not so yet the
  /// state of a gate that is `open` or shut.
  ///
  /// They are written without any work round them, as those of a wing gate
  /// are: a gate lets all light through in every state, and nothing beside
  /// it hangs on it.
  ///
  /// # Panics
  ///
  /// When a cell refuses its block, which `standing_tally` rules out.
  fn write_tally(&mut self, gate: &TallyGate, open: bool) {
    for (at, state) in gate.cells().into_iter().zip(gate.blocks(open)) {
      if self.world.block(at) != Some(state) {
        self
          .world
          .set_block(at, state, SetBlockFlags::RAW)
          .unwrap_or_else(|e| panic!("a cell of a gate {at:?}: {e:?}"));
      }
    }
  }

  /// What the gate `gate` has to know of this tick. `over` is whether he has
  /// won, when a fight in its arena has just ended.
  fn news_of(&self, gate: &TallyGate, over: Option<bool>) -> TallyNews {
    let (site, level, arena) = gate.key;
    let is_won = self.level.strongholds.has_credit(site, level, arena);
    let him = self.solid_body();
    // Things that lie there are no hindrance to a leaf.
    let in_the_arc = |arc: Aabb| {
      let others = || self.entities.occupant_boxes().into_iter();
      him.is_some_and(|him| him.intersects(&arc))
        || others().any(|(body, lives)| lives && body.intersects(&arc))
    };
    TallyNews {
      told: self.told(gate),
      seen: self.sees_tally(gate),
      counts: !gate.is_exit && !is_won,
      jumps: gate.arc().is_some_and(in_the_arc),
      over,
    }
  }

  /// Whether he is in the room before the gate `gate`, or in the opening
  /// that leads there (`TallyGate::is_before`; R697).
  ///
  /// One who leans on a shut gate in an arena has an arm in its cells, but
  /// he is not on his way to the room behind it: the gate of the next arena
  /// must not count itself in the middle of a wave.
  fn sees_tally(&self, gate: &TallyGate) -> bool {
    let [x, y, z] = gate.way.lo;
    let blocks = &self.world.content().blocks;
    let way = self.world.block(BlockPos::new(x, y, z));
    // A door is air and has no such key.
    let is_shut = way.is_some_and(|state| {
      blocks.value(state, PropertyKey::Open) == Some(0)
    });
    let leans = is_shut && self.arena_here().is_some();
    let him = self.solid_body().filter(|_| !leans);
    him.is_some_and(|him| gate.is_before(&him))
  }

  /// The rule by which the gate `gate` goes in this tick: the first one that
  /// holds, in the order of `TallyTold` (R697).
  fn told(&self, gate: &TallyGate) -> TallyTold {
    let key = Some(gate.key);
    if self.fight.as_ref().map(|fight| fight.key()) == key {
      TallyTold::Barred
    } else if self.holds_tally(gate) {
      TallyTold::Held
    } else if self.tallies.won == key {
      TallyTold::Won
    } else if self.tallies.lost.map(|(lost, _)| lost) == key {
      TallyTold::Lost
    } else if self.calls_tally(gate) {
      TallyTold::Called
    } else {
      TallyTold::Quiet
    }
  }

  /// Whether a body is in the opening of `gate`: his, that of a creature, or
  /// a thing.
  fn holds_tally(&self, gate: &TallyGate) -> bool {
    let room = gate.room();
    self.solid_body().is_some_and(|him| him.intersects(&room))
      || self.entities.occupied(room)
  }

  /// Whether he calls the gate `gate`: he lives, is no spectator, and is
  /// near it.
  fn calls_tally(&self, gate: &TallyGate) -> bool {
    let him = self.solid_body().filter(|_| !self.player.dead);
    him.is_some_and(|him| gate.is_called_by(&him))
  }

  /// His body as the gates have it: none for a spectator, who goes through
  /// all blocks and whom no gate minds.
  fn solid_body(&self) -> Option<Aabb> {
    let goes_through = self.player.game_mode == GameMode::Spectator;
    (!goes_through).then(|| self.player.body.aabb())
  }

  /// Whether of the two gates of its arena, among `gates`, `gate` is the one
  /// nearer to him. When they are as far it is the way in.
  fn is_nearer(&self, gate: &TallyGate, gates: &[TallyGate]) -> bool {
    let him = self.player.body.pos;
    let far = |gate: &TallyGate| (gate.foot.center() - him).length_sq();
    let both = gates.iter().filter(|other| other.key == gate.key);
    let nearest = both.min_by(|a, b| far(a).total_cmp(&far(b)));
    nearest.is_some_and(|other| other.foot == gate.foot)
  }

  /// Plays `voices` from the middle of the gate `gate`, each at its own
  /// pitch and volume.
  ///
  /// # Panics
  ///
  /// When a pitch is not from 0.5 to 2, which a clip is held to (L6259).
  fn play_tally(&mut self, gate: &TallyGate, voices: &[TallyVoice]) {
    let place = VoicePlace::At(gate.room().center());
    for &TallyVoice { sound, pitch, level } in voices {
      assert!((0.5..=2.0).contains(&pitch), "{sound:?} at pitch {pitch}");
      self.sound_count += 1;
      let count = self.sound_count;
      self
        .audio
        .play_sound_level_at(sound, count, pitch, level, place);
    }
  }
}

// What is seen, and what a gate says.
impl Session {
  /// All gates before the challenge rooms that a frame draws, and no others
  /// (R697): those of his level, and that by which one comes from the level
  /// above into its reward room, within `TALLY_FAR` blocks of his eye and
  /// `TALLY_HEIGHT` of his feet in height. What lies outside the view the
  /// renderer leaves out.
  pub fn tally_sights(&self) -> Vec<TallySight> {
    let eye = self.player.eye_pos();
    let feet = self.player.body.pos.y;
    let within = |gate: &TallyGate| {
      let up = f64::from(gate.foot.y) - feet;
      is_looked_at(gate, self.tallies.level)
        && up.abs() <= TALLY_HEIGHT
        && (gate.room().center() - eye).length() <= TALLY_FAR
    };
    let gates = self.tallies.gates.iter();
    gates
      .filter(|(gate, _)| within(gate))
      .map(|(gate, motion)| motion.sight(gate, self.is_whole(gate, eye)))
      .collect()
  }

  /// Whether the gate `gate` is drawn with its edges for one whose eye is at
  /// `eye`: it is near, and it is in the room he is in, or in the next one
  /// while the passage between is open, which a gate is while it does not
  /// stand shut, and a door always. Of the others he sees through a window
  /// over the Well only the faces.
  fn is_whole(&self, gate: &TallyGate, eye: Vec3) -> bool {
    let him = BlockPos::containing(self.player.body.aabb().center());
    // In an opening he is in both of the rooms that it joins.
    let is_in = |room: &CellBox| room.expand(1).contains(him);
    let sees = |room: &CellBox| {
      let mut gates = self.tallies.gates.iter();
      is_in(room)
        || gates.any(|(way, motion)| {
          let leads = (way.fought == *room && is_in(&way.before))
            || (way.before == *room && is_in(&way.fought));
          leads && !motion.is_closed()
        })
    };
    let near = (gate.room().center() - eye).length() <= TALLY_WHOLE;
    near
      && (sees(&gate.fought)
        || sees(&gate.before)
        || gate.porch.is_some_and(|porch| is_in(&porch)))
  }

  /// Answers to two empty hands on the shut gate cell `pos`: one line, when
  /// a fight bars the gate, and at most once in `TALLY_SAYS` ticks (R697). A
  /// gate that nothing bars says nothing, for it is about to open.
  pub(super) fn touch_tally(&mut self, pos: BlockPos) {
    let Some((site, level, arena)) = self.fight.as_ref().map(|f| f.key())
    else {
      return;
    };
    let Some(cells) = self.sync.cells_of(site) else {
      return;
    };
    let now = self.world.game_time;
    let last = self.tallies.said;
    let waits = last.is_some_and(|at| now < at + u64::from(TALLY_SAYS));
    if waits || !cells.gate_cells(level, arena).contains(&pos) {
      return;
    }
    self.tallies.said = Some(now);
    self.chat.push(tally_of(LINES, level).to_owned());
  }
}

/// Whether the gate `gate` is looked at and drawn for one on the level
/// `level`: it is one of that level, or the way out of the last arena of the
/// level above, whose room lies behind a door of the hall.
fn is_looked_at(gate: &TallyGate, level: u8) -> bool {
  let (_, own, arena) = gate.key;
  let above = own + 1 == level && arena + 1 == STRONGHOLD_ARENAS;
  own == level || (above && gate.is_exit)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, ItemKind, RockKind};
  use haiku_core::{
    tally_ticks, Direction, Rng, TallyLight, TallyMove, TALLY_COUNT_STEP,
    TALLY_FREE, TALLY_LEAD, TALLY_MEET,
  };
  use haiku_gen::{PlanPart, StrongholdPlan};
  use haiku_items::ItemStack;
  use haiku_player::PlayerInput;

  use super::super::ship_cmd::yaw_to;
  use super::super::stronghold_fixture::{
    arena_part, go, kill_defenders, middle, open, room, run, scratch,
    site_of, stand, step_to, wait_ring,
  };
  use super::*;
  use crate::fight::Fight;

  /// The ticks after which a gate that nobody calls any more is shut, at
  /// every level.
  const SHUTS: u32 = 2 * TALLY_LINGER;

  /// Everything that one test needs of the world.
  struct Scene {
    session: Session,
    plan: Arc<StrongholdPlan>,
    /// The first built level.
    level: u8,
    /// Its gates, in the order of the way.
    six: Vec<TallyGate>,
  }

  /// A session on a new world whose player stands in the hall of the first
  /// level of the nearest stronghold. The chunks of all six gates of the
  /// level are there: he was in its second arena first, as a spectator, from
  /// where none of them is more than 2 chunks away.
  fn scene(tag: &str) -> Scene {
    let mut session = open(&scratch(tag));
    let (site, plan) = site_of(&session);
    let level = site.first_number();
    let gates = TallyGate::all_of(&plan, Content::get());
    let second = middle(&room(&plan, arena_part(1), level));
    wait_ring(&mut session, second);
    go(&mut session, middle(&room(&plan, PlanPart::Staging, level)));
    Scene {
      session,
      plan,
      level,
      six: gates[..6].to_vec(),
    }
  }

  impl Scene {
    /// Sets the player down in the hall.
    fn go_hall(&mut self) {
      let hall = room(&self.plan, PlanPart::Staging, self.level);
      stand(&mut self.session, middle(&hall));
    }

    /// Sets the player down in the middle of the arena `arena`, and runs the
    /// ticks in which a fight begins there.
    fn enter(&mut self, arena: u8) {
      let area = room(&self.plan, arena_part(arena), self.level);
      go(&mut self.session, middle(&area));
    }

    /// Wins all arenas of the level by the record.
    fn win_all(&mut self) {
      let (site, level, _) = self.six[0].key;
      for arena in 0..STRONGHOLD_ARENAS {
        self
          .session
          .stronghold_record_mut()
          .grant(site, level, arena);
      }
    }

    /// Whether a body may pass the gate `which` of the six.
    fn is_open(&self, which: usize) -> bool {
      let open = self.session.standing_tally(&self.six[which]);
      open.expect("the gate stands in loaded chunks")
    }

    /// What a frame draws of the gate `which` of the six.
    fn sight(&self, which: usize) -> TallySight {
      let foot = self.six[which].foot;
      let sights = self.session.tally_sights();
      let mut sights = sights.into_iter();
      sights.find(|sight| sight.foot == foot).expect("it is drawn")
    }

    /// Runs `n` ticks in which nothing can kill him.
    fn endure(&mut self, n: u32, input: &PlayerInput) {
      for _ in 0..n {
        let player = &mut self.session.player;
        player.health = player.max_health();
        self.session.tick(input).expect("ticks");
      }
    }
  }

  /// The point on the floor `out` blocks before the middle of the wall in
  /// which `gate` is, on the side of the room before it.
  fn before(gate: &TallyGate, out: f64) -> Vec3 {
    let floor = gate.foot.center() - Vec3::new(0.0, 0.5, 0.0);
    floor + step_to(gate.arena.opposite()) * out
  }

  /// What the chat gets when two empty hands touch the cell `at`.
  fn touch(session: &mut Session, at: BlockPos) -> Vec<String> {
    let before = session.chat.len();
    session.touch_tally(at);
    session.chat.split_off(before)
  }

  /// The middle of the way to the room before `gate`, on its floor.
  fn in_the_way(gate: &TallyGate) -> Vec3 {
    let (lo, hi) = (gate.way.lo, gate.way.hi);
    Vec3::new(
      f64::from(lo[0] + hi[0]) / 2.0 + 0.5,
      f64::from(lo[1]),
      f64::from(lo[2] + hi[2]) / 2.0 + 0.5,
    )
  }

  #[test]
  fn r697_six_gates_stand_shut_in_new_land_and_open_from_both_sides() {
    let mut t = scene("r697_open");
    for which in 0..6 {
      assert!(!t.is_open(which), "gate {which}");
      let sight = t.sight(which);
      assert_eq!(sight.level, t.level, "gate {which}");
      assert_eq!(sight.moves, TallyMove::Shut, "gate {which}");
      assert_eq!(sight.light, TallyLight::Rest, "gate {which}");
      // From the hall one sees through a door into the first room alone.
      assert_eq!(sight.whole, which == 0, "gate {which}");
    }
    assert_eq!(t.session.tally_sights().len(), 6);
    t.win_all();
    for which in 0..6 {
      for out in [4.0, -3.0] {
        let place = before(&t.six[which], out);
        stand(&mut t.session, place);
        run(&mut t.session, 20);
        assert!(t.is_open(which), "gate {which} from {out}");
        assert_eq!(t.sight(which).light, TallyLight::Awake);
        t.go_hall();
        run(&mut t.session, SHUTS);
        assert!(!t.is_open(which), "gate {which} from {out}");
        assert_eq!(t.sight(which).light, TallyLight::Rest);
      }
    }
    assert!(t.session.fight().is_none(), "the level is won");
    t.session.close().expect("closes");
  }

  #[test]
  fn r697_a_gate_counts_itself_from_the_way_that_leads_to_it() {
    let mut t = scene("r697_count");
    let gate = t.six[0];
    let level = t.level;
    let notes = usize::from(level) * TallyVoice::note(level, 0).len();
    let notes = u64::try_from(notes).expect("a few notes");
    let count = u32::from(level) * tally_of(TALLY_COUNT_STEP, level);
    for visit in 0..2 {
      let before = t.session.sound_count;
      stand(&mut t.session, in_the_way(&gate));
      run(&mut t.session, 1);
      let first = TallyLight::Count {
        lit: 0,
        ticks: 0.0,
      };
      assert_eq!(t.sight(0).light, first, "visit {visit}");
      run(&mut t.session, count);
      assert_eq!(t.sight(0).light, TallyLight::Waking(0.0));
      run(&mut t.session, 100);
      assert_eq!(t.sight(0).light, TallyLight::Awake);
      let heard = t.session.sound_count - before;
      assert_eq!(heard, notes, "the tune once, visit {visit}");
      assert!(!t.is_open(0), "he has not called it");
      t.go_hall();
      run(&mut t.session, 2);
      assert_eq!(t.sight(0).light, TallyLight::Rest, "visit {visit}");
    }
    // Won, it wakes without a sound.
    t.win_all();
    let before = t.session.sound_count;
    stand(&mut t.session, in_the_way(&gate));
    run(&mut t.session, 1);
    assert_eq!(t.sight(0).light, TallyLight::Waking(0.0));
    run(&mut t.session, 100);
    assert_eq!(t.session.sound_count, before);
    t.session.close().expect("closes");
  }

  #[test]
  fn r697_of_the_rules_that_hold_the_first_one_decides() {
    let mut t = scene("r697_order");
    let gate = t.six[0];
    let told = |t: &Scene| t.session.told(&gate);
    assert_eq!(told(&t), TallyTold::Quiet, "he is in the hall");
    stand(&mut t.session, before(&gate, 4.0));
    assert_eq!(told(&t), TallyTold::Called);
    t.session.tallies.lost = Some((gate.key, 5));
    assert_eq!(told(&t), TallyTold::Lost);
    t.session.tallies.won = Some(gate.key);
    assert_eq!(told(&t), TallyTold::Won);
    stand(&mut t.session, before(&gate, 0.0));
    assert_eq!(told(&t), TallyTold::Held);
    let home = gate.fought;
    let fight = Fight::new(gate.key, home, home.lo[1], Rng::new(1));
    t.session.fight = Some(fight);
    assert_eq!(told(&t), TallyTold::Barred, "a body in it opens nothing");
    // A fight in another arena of the level is none of its own.
    let (site, level, _) = gate.key;
    let other = (site, level, 1);
    t.session.fight =
      Some(Fight::new(other, home, home.lo[1], Rng::new(1)));
    assert_eq!(told(&t), TallyTold::Held);
    t.session.fight = None;
    // No gate minds a spectator, and the dead call none.
    t.session.tallies = TallyWatch::default();
    t.session.player.set_game_mode(GameMode::Spectator);
    assert_eq!(told(&t), TallyTold::Quiet, "a spectator is in it");
    t.session.player.set_game_mode(GameMode::Survival);
    stand(&mut t.session, before(&gate, 4.0));
    assert_eq!(told(&t), TallyTold::Called);
    t.session.player.dead = true;
    assert_eq!(told(&t), TallyTold::Quiet, "he is dead");
    // A thing in the opening holds it as he does.
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    let stack = ItemStack::of(stone, 1, Content::get());
    let place = before(&gate, 0.0) + Vec3::new(0.0, 1.0, 0.0);
    let mut rng = Rng::new(1);
    t.session
      .entities
      .drop_stacks(place, vec![stack], &mut rng);
    assert_eq!(told(&t), TallyTold::Held, "a stone lies in it");
  }

  #[test]
  fn r697_both_gates_are_solid_in_the_tick_in_which_the_fight_begins() {
    let mut t = scene("r697_slam");
    let (way_in, way_out) = (t.six[0], t.six[1]);
    // He stands in the opening, which is free for him, and no fight begins.
    stand(&mut t.session, before(&way_in, 0.0));
    run(&mut t.session, 20);
    assert!(t.session.fight().is_none());
    assert!(t.is_open(0) && !t.is_open(1));
    // One step more.
    stand(&mut t.session, before(&way_in, -2.0));
    run(&mut t.session, 1);
    let fight = t.session.fight().expect("it begins at once");
    assert_eq!(fight.key(), way_out.key);
    assert!(!t.is_open(0) && !t.is_open(1), "all 24 cells are solid");
    let still = PlayerInput::default();
    let slam = tally_ticks(t.level, TallyMove::Slam);
    for tick in 1..=slam + 20 {
      t.endure(1, &still);
      assert!(t.session.fight().is_some(), "tick {tick}");
      assert!(!t.is_open(0) && !t.is_open(1), "tick {tick}");
      let sight = t.sight(0);
      let want = if tick <= slam {
        TallyMove::Slam
      } else {
        TallyMove::Barred
      };
      assert_eq!(sight.moves, want, "tick {tick}");
      let red = tick >= tally_of(TALLY_MEET, t.level);
      assert_eq!(sight.light == TallyLight::Wave, red, "tick {tick}");
      // The way out was shut already.
      assert_eq!(t.sight(1).light, TallyLight::Wave, "tick {tick}");
    }
  }

  #[test]
  fn r697_who_leans_on_a_barred_gate_or_throws_a_pearl_stays_in_the_fight() {
    let mut t = scene("r697_lean");
    for which in 0..6 {
      let gate = t.six[which];
      let (_, _, arena) = gate.key;
      t.enter(arena);
      assert!(t.session.fight().is_some(), "gate {which}");
      let out = step_to(gate.arena.opposite());
      let wall = before(&gate, 0.0);
      let on = PlayerInput {
        forward: 1.0,
        yaw: yaw_to(gate.arena.opposite()),
        ..PlayerInput::default()
      };
      stand(&mut t.session, before(&gate, -1.5));
      let mut nearest = f64::MIN;
      for tick in 0..40 {
        t.endure(1, &on);
        assert!(t.session.fight().is_some(), "gate {which}, tick {tick}");
        // Behind the way out is the room of the next gate, which sleeps on.
        if gate.is_exit && which < 5 {
          let next = t.sight(which + 1).light;
          assert_eq!(next, TallyLight::Rest, "gate {which}, tick {tick}");
        }
        let feet = t.session.player.body.pos;
        nearest = nearest.max((feet - wall).dot(out));
      }
      // Half of him, 0.3, and half of the shut pane, 0.25, before the middle
      // of the wall. The cells of the gate begin 0.5 before it.
      assert!((nearest + 0.55).abs() < 0.01, "gate {which}: {nearest}");
      stand(&mut t.session, before(&gate, -3.0));
      let hand = before(&gate, -2.5) + Vec3::new(0.0, 1.5, 0.0);
      t.session.entities.shoot_pearl(hand, out * 1.5);
      for tick in 0..5 {
        t.endure(1, &PlayerInput::default());
        assert!(t.session.fight().is_some(), "gate {which}, tick {tick}");
      }
      assert_eq!(t.session.arena_here(), Some(gate.key), "gate {which}");
    }
  }

  #[test]
  fn r697_after_a_win_both_gates_stay_open_until_he_has_left() {
    let mut t = scene("r697_win");
    t.enter(1);
    // Until the marks are red and the bars across.
    t.endure(20, &PlayerInput::default());
    kill_defenders(&mut t.session);
    let mut ticks = 0;
    while t.session.fight().is_some() {
      assert!(!t.is_open(2) && !t.is_open(3));
      t.endure(1, &PlayerInput::default());
      ticks += 1;
      assert!(ticks < 10, "the wave is dead");
    }
    let free = tally_of(TALLY_LEAD, t.level) + tally_of(TALLY_FREE, t.level);
    for tick in 1..=free {
      let heard = t.session.sound_count;
      run(&mut t.session, 1);
      for which in [2, 3] {
        assert_eq!(t.is_open(which), tick >= free, "{which}, tick {tick}");
      }
      if tick == 1 {
        assert_eq!(t.sight(2).light, TallyLight::Won(1.0));
        assert_eq!(t.sight(3).light, TallyLight::Won(1.0));
        // Of the two of them one is heard.
        let heard = t.session.sound_count - heard;
        let chord = TallyVoice::end(t.level, true).len();
        let bar =
          TallyVoice::of_move(t.level, TallyMove::Won, -1.0, 1.0).len();
        assert_eq!(heard, (chord + bar) as u64);
      }
    }
    run(&mut t.session, 200);
    assert!(t.is_open(2) && t.is_open(3), "he is in the arena still");
    t.go_hall();
    run(&mut t.session, SHUTS);
    assert!(!t.is_open(2) && !t.is_open(3), "he has left it");
  }

  #[test]
  fn r697_after_a_loss_the_gates_open_and_shut_again() {
    let mut t = scene("r697_loss");
    t.enter(0);
    t.endure(20, &PlayerInput::default());
    assert_eq!(t.sight(0).moves, TallyMove::Barred);
    // As a command does it.
    t.go_hall();
    run(&mut t.session, 1);
    assert!(t.session.fight().is_none(), "he has left the arena");
    run(&mut t.session, 1);
    assert_eq!(t.sight(0).light, TallyLight::Lost(1.0));
    assert_eq!(t.sight(1).light, TallyLight::Lost(1.0));
    run(&mut t.session, 20);
    assert!(t.is_open(0) && t.is_open(1), "the gates open all the same");
    run(&mut t.session, SHUTS);
    assert!(!t.is_open(0) && !t.is_open(1), "nobody is there");
  }

  #[test]
  fn r697_a_barred_gate_has_a_line_for_a_hand_and_says_it_at_times() {
    let mut t = scene("r697_lines");
    let cells = t.session.gated_cells().expect("a stronghold is near");
    let gate_of = |level: u8| {
      let mut gates = cells.tallies().iter();
      *gates.find(|g| g.level() == level).expect("a level has gates")
    };
    for level in t.level..=5 {
      let session = &mut t.session;
      let gate = gate_of(level);
      session.fight = None;
      assert!(touch(session, gate.foot).is_empty(), "nothing bars it");
      let home = gate.fought;
      let fight = Fight::new(gate.key, home, home.lo[1], Rng::new(1));
      session.fight = Some(fight);
      let beside = gate.foot.add(0, -1, 0);
      assert!(touch(session, beside).is_empty(), "that is the floor");
      let line = LINES[usize::from(level) - 1];
      assert_eq!(touch(session, gate.foot), [line]);
      session.world.game_time += u64::from(TALLY_SAYS) - 1;
      assert!(touch(session, gate.foot).is_empty(), "it has just said so");
      session.world.game_time += 1;
      assert_eq!(touch(session, gate.foot), [line]);
      session.world.game_time += u64::from(TALLY_SAYS);
    }
  }

  #[test]
  fn r697_a_gate_has_its_edges_in_the_rooms_that_he_sees_into() {
    let mut t = scene("r697_whole");
    t.win_all();
    t.enter(1);
    let whole = |t: &Scene| -> Vec<bool> {
      (0..6).map(|which| t.sight(which).whole).collect()
    };
    let shut = [false, false, true, true, false, false];
    assert_eq!(whole(&t), shut, "the two of his arena");
    // Both open: he sees into the rooms beside it.
    for (gate, motion) in &mut t.session.tallies.gates {
      if gate.key.2 == 1 {
        *motion = TallyMotion::resting(gate.level(), true);
      }
    }
    let open = [false, true, true, true, true, false];
    assert_eq!(whole(&t), open, "the next room on both sides");
    // In an opening he is in both rooms at once.
    let gate = t.six[1];
    stand(&mut t.session, before(&gate, 0.0));
    let sides = whole(&t);
    assert_eq!(sides[..3], [true, true, true], "arena and corner room");
  }

  #[test]
  fn r697_only_the_gates_of_his_level_are_looked_at() {
    let t = scene("r697_level");
    let cells = t.session.gated_cells().expect("a stronghold is near");
    for level in t.level..=5 {
      let seen = |gate: &&TallyGate| is_looked_at(gate, level);
      let gates: Vec<&TallyGate> =
        cells.tallies().iter().filter(seen).collect();
      let above = gates.iter().filter(|g| g.level() < level).count();
      // From the hall one sees back into the reward room of the level above.
      assert_eq!(above, usize::from(level > t.level), "level {level}");
      assert_eq!(gates.len(), 6 + above, "level {level}");
      let last = gates.iter().filter(|g| g.level() < level);
      let ways: Vec<Direction> = last.map(|g| g.arena).collect();
      assert!(ways.iter().all(|side| *side == Direction::North));
    }
    assert_eq!(t.session.tallies.level, t.level, "he is in the first hall");
    assert_eq!(t.session.tallies.gates.len(), 6);
  }
}
