//! The scene of an End ship: her awakening tick by tick, the look that she
//! keeps, and what is heard aboard while she sails
//! (docs/end_ship_design.md, 7.11, 15 and 16.2; R603).
//!
//! Which ship wakes, and at which tick she is, the voyage says: it calls
//! the three functions here in every tick. They forgive a tick that comes
//! twice or not at all, as after a load or a command. A cell is written
//! only when it is not yet as it should be, and `keep_look` goes round all
//! of them. A sound of the scene starts only when the tick before its own
//! was the last one heard, so it never starts twice, and one that was
//! jumped over is left out.
//!
//! Every place here is one of the docks, where the blocks of the ship lie.
//! `Session::hear` brings it to the ear of a player in the land (R605,
//! R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_content::{BlockKind, PropertyKey};
use haiku_core::{Aabb, BlockPos, ChunkPos, PosMap, Vec3};
use haiku_gen::{GreatShip, ShipChange, ShipChangeKind, ShipPlan};
use haiku_save::WAKING_TICKS;
use haiku_world::SetBlockFlags;

use super::{block_centre, block_feet, toward, Session};
use crate::near_ship::distance_to;
use crate::ship_look::ShipLook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick of the awakening at which the mooring lets go.
const LEAVES_AT: u32 = WAKING_TICKS;

/// The tick of the awakening at which the castle opens: its wing gates part
/// (`gates.rs`; R632), and in a ship of the older plan its iron doors stand
/// open.
pub(super) const CASTLE_OPENS: u32 = 240;

/// What is heard at one tick of the awakening, and at which cell of the
/// plan; without a cell it is the voice of the whole ship (`ship_voice`).
/// Section 15 of the design (APPROX, R603).
///
/// The vein and the sails have rules of their own (`VEIN`, `SAILS`). The
/// loom is heard by itself: it takes the fruit, its shuttle runs and its
/// wings lie ready whether a ship wakes or not (R601).
const CUES: [(u32, Sound, Option<[i32; 3]>); 25] = [
  (180, Sound::Heartbeat, None),
  (200, Sound::LightReturns, None),
  // The second branch, at each eighth step: past the player, over the
  // bridge and up at the front window.
  (200, Sound::VeinClick, Some([106, 33, 16])),
  (208, Sound::VeinClick, Some([115, 32, 16])),
  (216, Sound::VeinClick, Some([123, 32, 16])),
  (220, Sound::Heartbeat, None),
  (224, Sound::VeinClick, Some([131, 32, 16])),
  (232, Sound::VeinClick, Some([139, 32, 16])),
  // The iron doors of the castle, in its after and its forward wall, while
  // she has them still (R632).
  (CASTLE_OPENS, Sound::IronDoor, Some([100, 21, 16])),
  (CASTLE_OPENS, Sound::IronDoor, Some([146, 21, 16])),
  (240, Sound::VeinClick, Some([146, 34, 16])),
  (250, Sound::Heartbeat, None),
  (260, Sound::Reveal, None),
  (275, Sound::Heartbeat, None),
  (295, Sound::Heartbeat, None),
  (310, Sound::Heartbeat, None),
  (325, Sound::Heartbeat, None),
  (340, Sound::Heartbeat, None),
  // The golden point at the end of the line on the map.
  (392, Sound::Chime, Some([128, 20, 16])),
  (440, Sound::Horn, None),
  (520, Sound::MooringParts, Some(ShipPlan::GATE)),
  (525, Sound::MooringParts, Some(ShipPlan::GATE)),
  (530, Sound::MooringParts, Some(ShipPlan::GATE)),
  (535, Sound::MooringParts, Some(ShipPlan::GATE)),
  (LEAVES_AT, Sound::ShipLeaves, None),
];

/// The first and the last tick in which a lamp of the vein lights, from the
/// loom to the Heart, one lamp a tick.
const VEIN: (u32, u32) = (40, 109);

/// Every so many lamps of the vein one clicks.
const VEIN_CLICK: u32 = 4;

/// Where the sails fall: the middle of the cloth of each yard, the first
/// tick in which it is heard, and the last tick in which it falls. The
/// masts are heard one after the other. The last one is the arch before the
/// front window.
const SAILS: [([i32; 3], u32, u32); 4] = [
  ([44, 43, 16], 306, 366),
  ([74, 54, 16], 312, 402),
  ([92, 48, 16], 318, 378),
  ([148, 39, 16], 306, 366),
];

/// The ticks between two sounds of the same sail.
const SAIL_TICKS: u32 = 18;

/// The cells of a ship that `keep_look` looks at in a tick (APPROX, R603).
const LOOK_CELLS: usize = 64;

/// How far from the eye the voice of the ship sounds, in blocks, for one
/// who is aboard (APPROX, R603). The fire of the house is heard so too
/// (R604).
pub(super) const VOICE_REACH: f64 = 6.0;

/// The speed of a ship at her fastest, in blocks a tick (7.5).
const TOP_SPEED: f64 = 1.5;

/// The loudness of the hum aboard a ship that lies still (APPROX, R603).
const HUM_AT_REST: f64 = 0.25;

/// What her top speed adds to the hum (APPROX, R603).
const HUM_OF_SPEED: f64 = 0.55;

/// The distance from the hull at which the hum has died away, in blocks
/// (APPROX, R603).
const HUM_REACH: f64 = 64.0;

/// How much the loudness of the hum changes in a tick (APPROX, R603).
const HUM_STEP: f32 = 0.02;

/// The loudness of the wind at top speed on the open deck (APPROX, R603).
const WIND_ON_DECK: f64 = 0.5;

/// The loudness of the wind at top speed under a roof (APPROX, R603).
const WIND_INSIDE: f64 = 0.2;

/// The sky light of a cell with nothing above it.
const OPEN_SKY: u8 = 15;

/// The ticks between two beats of the Heart under way (APPROX, R603).
const BEAT_TICKS: u64 = 60;

/// How far the Heart is heard, in blocks (APPROX, R603).
const BEAT_REACH: f64 = 16.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the session remembers of its End ships from tick to tick (R603).
/// Runtime only: a load begins with none of it.
#[derive(Debug, Default)]
pub(super) struct ShipScene {
  /// Where `keep_look` goes on, for each ship by her id.
  rounds: PosMap<ChunkPos, usize>,
  /// The last tick of an awakening that was heard, with the ship.
  woken: Option<(ChunkPos, u32)>,
  /// The last tick under way that was heard, with the ship.
  sailed: Option<(ChunkPos, u32)>,
  /// The loudness of the hum, from 0 to 1.
  pub(super) hum: f32,
  /// The loudness of the wind over the ship that the player hears, from 0
  /// to 1.
  pub(super) wind: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Plays what the awakening of `ship` sounds like at `tick`, and changes
  /// the cells that are due (section 15 of the design; R603).
  ///
  /// The sounds are left out when the tick before this one was not the last
  /// that was heard: at a tick that comes again, after a load, after a
  /// command, and at tick 0, which has none. That of the iron doors belongs
  /// to a ship of the older plan alone (R632).
  pub(super) fn tick_awakening(&mut self, ship: &GreatShip, tick: u32) {
    for change in due_at(tick) {
      self.dress_cell(ship, change, true);
    }
    if tick == CASTLE_OPENS {
      for half in castle_doors() {
        self.dress_cell(ship, &half, true);
      }
    }
    let in_turn = follows(self.ship_scene.woken, ship.id(), tick);
    self.ship_scene.woken = Some((ship.id(), tick));
    if !in_turn {
      return;
    }
    for (sound, cell) in cues(tick) {
      let at = cell.map(|cell| ship.dock_cell(cell));
      let no_door = at.is_none_or(|at| !self.has_door(at));
      if sound == Sound::IronDoor && no_door {
        continue;
      }
      let place = match at {
        Some(at) => VoicePlace::At(block_centre(at)),
        None => self.ship_voice(ship),
      };
      self.play_sound(sound, place);
    }
  }

  /// Makes up to `LOOK_CELLS` cells of `ship` agree with `look`, going
  /// round the changes of her awakening and her iron doors, so that every
  /// cell is right after 21 ticks, whatever a load, a jump of the clock or a
  /// chunk that came late has left (R603). `dress_cell` says which cells
  /// have to wait. Her wing gates are looked after in every tick
  /// (`tick_gates`; R632).
  pub(super) fn keep_look(&mut self, ship: &GreatShip, look: ShipLook) {
    let (changes, doors) = (ShipPlan::get().changes(), doors_in(look));
    let cells = changes.len() + doors.len();
    let rounds = &mut self.ship_scene.rounds;
    let from = rounds.get(&ship.id()).copied().unwrap_or(0);
    rounds.insert(ship.id(), (from + LOOK_CELLS) % cells);
    for step in 0..LOOK_CELLS {
      let place = (from + step) % cells;
      match place.checked_sub(changes.len()) {
        None => {
          let change = &changes[place];
          self.dress_cell(ship, change, look.has_woken(change.tick));
        }
        Some(half) => {
          let (half, opens) = &doors[half];
          self.dress_cell(ship, half, *opens);
        }
      }
    }
  }

  /// Opens the door of the master's cabin of `ship`, for one who leaves her
  /// in his sleep (docs/aether_design.md, 8.3; R618). He never sees her at
  /// the quay, where the door opens by itself, and without this the book in
  /// that cabin would be out of his reach. A door that is open stays open,
  /// also at her own pier.
  pub(super) fn open_cabin(&mut self, ship: &GreatShip) {
    for half in cabin_door() {
      self.dress_cell(ship, &half, true);
    }
  }

  /// Sets the hum of `sailing`, the wind over her deck, the beat of her
  /// Heart and the horn at half way: section 16.2 of the design (R603). It
  /// is the ship under way with the tick of her journey, the ticks of the
  /// whole journey and her speed in blocks a tick, and `None` when no ship
  /// is under way.
  ///
  /// Behind the loading screen she stands still, and nothing is heard.
  ///
  /// The sound of her leaving belongs to the tick in which the awakening is
  /// over. It is played here when `tick_awakening` was not called for that
  /// tick.
  pub(super) fn tick_ship_sounds(
    &mut self,
    sailing: Option<(&GreatShip, u32, u32, f64)>,
  ) {
    let heard = sailing.filter(|_| !self.curtain);
    let Some((ship, tick, ticks, speed)) = heard else {
      self.ship_scene.sailed = None;
      self.ship_scene.wind = 0.0;
      self.hum_toward(0.0);
      return;
    };
    let id = ship.id();
    let aboard = self.aboard() == Some(id);
    let ear = self.ear_beside(ship);
    let hum = ear.map_or(0.0, |ear| {
      let away = if aboard {
        0.0
      } else {
        distance_to(&ship.hull(), ear)
      };
      hum_level(away, speed)
    });
    self.hum_toward(hum);
    self.ship_scene.wind = if aboard {
      let above = BlockPos::containing(self.player.eye_pos());
      let open = self.world.sky_light(above) == Some(OPEN_SKY);
      wind_level(open, speed)
    } else {
      0.0
    };
    if follows(self.ship_scene.woken, id, LEAVES_AT) {
      self.ship_scene.woken = Some((id, LEAVES_AT));
      self.play_sound(Sound::ShipLeaves, self.ship_voice(ship));
    }
    let heart = block_centre(ship.dock_cell(ShipPlan::HEART));
    let near = ear.is_some_and(|e| (heart - e).length() <= BEAT_REACH);
    if near && self.world.game_time.is_multiple_of(BEAT_TICKS) {
      self.play_sound(Sound::Heartbeat, VoicePlace::At(heart));
    }
    let in_turn = follows(self.ship_scene.sailed, id, tick);
    self.ship_scene.sailed = Some((id, tick));
    if in_turn && tick == ticks / 2 {
      self.play_sound(Sound::Horn, self.ship_voice(ship));
    }
  }

  /// Gives the cell of `change` its block in a ship that is `awake` in it,
  /// or asleep.
  ///
  /// Four things come before that. A cell whose chunk is not `Full` is left
  /// alone. So is the place of an iron door that has none, as in the castle
  /// of a ship with wing gates (R632). A door is open when one of its halves
  /// is, since a door that opened stays open. And cloth and gate do not
  /// close on somebody: their cell waits until it is free (the design says
  /// so of the gate; the sails are our own addition, APPROX, R603).
  ///
  /// The block is written with its light and without a word to its
  /// neighbours: nothing beside it hangs on it, and a trunk of chorus or a
  /// rail must not ask itself anew whether it stands right.
  fn dress_cell(
    &mut self,
    ship: &GreatShip,
    change: &ShipChange,
    awake: bool,
  ) {
    let at = ship.dock_cell(change.cell);
    if !self.is_full(at.chunk()) {
      return;
    }
    let is_door = change.kind == ShipChangeKind::Door;
    if is_door && !self.has_door(at) {
      return;
    }
    let awake = awake || (is_door && self.iron_door_open(at));
    let state = ship.change_state(change, awake, self.world.content());
    if self.world.block(at) == Some(state) {
      return;
    }
    let closes =
      matches!(change.kind, ShipChangeKind::Gate | ShipChangeKind::Sail);
    if awake && closes && self.body_in(at) {
      return;
    }
    self
      .world
      .set_block(at, state, SetBlockFlags::LIGHT)
      .expect("a cell of a ship lies in a full chunk and in its heights");
  }

  /// Whether the cell `at` holds one half of an iron door.
  fn has_door(&self, at: BlockPos) -> bool {
    let blocks = &self.world.content().blocks;
    let state = self.world.block(at);
    state.is_some_and(|state| blocks.kind_of(state) == BlockKind::IronDoor)
  }

  /// Whether the iron door with one half in the cell `at` stands open: this
  /// half, or the one above or below it.
  fn iron_door_open(&self, at: BlockPos) -> bool {
    let blocks = &self.world.content().blocks;
    (-1..=1).any(|up| {
      self.world.block(at.add(0, up, 0)).is_some_and(|state| {
        blocks.kind_of(state) == BlockKind::IronDoor
          && blocks.value(state, PropertyKey::Open) == Some(1)
      })
    })
  }

  /// Whether the player or a thing or a creature is in the cell `at`.
  fn body_in(&self, at: BlockPos) -> bool {
    let cell = Aabb::of_body(block_feet(at), 1.0, 1.0);
    self.player.body.aabb().intersects(&cell)
      || self.entities.occupied(cell)
  }

  /// Where a sound of the whole ship is played: near the eye toward the
  /// Heart for one who is aboard, so that he hears it everywhere and from
  /// the right side, and at the Heart for anybody else.
  fn ship_voice(&self, ship: &GreatShip) -> VoicePlace {
    let heart = block_centre(ship.dock_cell(ShipPlan::HEART));
    if self.aboard() == Some(ship.id()) {
      VoicePlace::Toward(heart, VOICE_REACH)
    } else {
      VoicePlace::At(heart)
    }
  }

  /// The eye of the player as a place of the docks of `ship`: his own when
  /// he is aboard, and `None` while she is not in view.
  fn ear_beside(&self, ship: &GreatShip) -> Option<Vec3> {
    let eye = self.player.eye_pos();
    if self.aboard() == Some(ship.id()) {
      return Some(eye);
    }
    let sights = self.ship_sights();
    let sight = sights.iter().find(|sight| sight.id == ship.id())?;
    Some(eye + self.eye_drift().now - sight.drift.now)
  }

  /// Brings the hum one step nearer to the loudness `wanted`.
  fn hum_toward(&mut self, wanted: f32) {
    self.ship_scene.hum = toward(self.ship_scene.hum, wanted, HUM_STEP);
    self.audio.set_hum(self.ship_scene.hum);
  }
}

/// Whether `tick` comes right after the tick `last` of the same ship.
fn follows(last: Option<(ChunkPos, u32)>, id: ChunkPos, tick: u32) -> bool {
  tick
    .checked_sub(1)
    .is_some_and(|before| last == Some((id, before)))
}

/// The two halves of the door of the master's cabin. It is in no list of
/// the awakening, since it opens at the quay.
fn cabin_door() -> [ShipChange; 2] {
  ShipPlan::CABIN_DOOR.map(|cell| ShipChange {
    cell,
    tick: 0,
    kind: ShipChangeKind::Door,
  })
}

/// The twelve halves of the iron doors that a ship of the plan before R632
/// has where the two lower rows of her wing gates would be. The plan knows
/// nothing of them any more, and a ship that is never rebuilt keeps them.
fn castle_doors() -> [ShipChange; 12] {
  std::array::from_fn(|i| {
    let half = i32::try_from(i).expect("twelve halves are few");
    let [x, y, z] = ShipPlan::WING_GATES[i / 6];
    ShipChange {
      cell: [x, y - 1 + half / 3 % 2, z - 1 + half % 3],
      tick: CASTLE_OPENS,
      kind: ShipChangeKind::Door,
    }
  })
}

/// Every half of an iron door that a ship may have, with whether it is open
/// in this look: that of the master's cabin at the quay alone, and those of
/// an older castle once she is awake.
fn doors_in(look: ShipLook) -> Vec<(ShipChange, bool)> {
  let docked = look == ShipLook::Docked;
  let cabin = cabin_door().map(|half| (half, docked));
  let opens = look.has_woken(CASTLE_OPENS);
  let castle = castle_doors().map(|half| (half, opens));
  cabin.into_iter().chain(castle).collect()
}

/// The changes of the awakening that are due at `tick`.
fn due_at(tick: u32) -> &'static [ShipChange] {
  let changes = ShipPlan::get().changes();
  let from = changes.partition_point(|change| change.tick < tick);
  let to = changes.partition_point(|change| change.tick <= tick);
  &changes[from..to]
}

/// What is heard at `tick` of the awakening, each with its cell of the
/// plan, or without one for the voice of the ship.
fn cues(tick: u32) -> Vec<(Sound, Option<[i32; 3]>)> {
  let mut out: Vec<(Sound, Option<[i32; 3]>)> = CUES
    .iter()
    .filter(|cue| cue.0 == tick)
    .map(|cue| (cue.1, cue.2))
    .collect();
  for (yard, first, last) in SAILS {
    if (first..=last).contains(&tick)
      && (tick - first).is_multiple_of(SAIL_TICKS)
    {
      out.push((Sound::SailFalls, Some(yard)));
    }
  }
  let (first, last) = VEIN;
  if (first..=last).contains(&tick)
    && (tick - first).is_multiple_of(VEIN_CLICK)
  {
    let lamps = due_at(tick).iter();
    out.extend(lamps.map(|lamp| (Sound::VeinClick, Some(lamp.cell))));
  }
  out
}

/// The part of her top speed that a ship makes, from 0 to 1.
fn part_of_top(speed: f64) -> f64 {
  (speed / TOP_SPEED).clamp(0.0, 1.0)
}

/// The loudness of the hum `away` blocks from the hull of a ship that makes
/// `speed` blocks a tick.
fn hum_level(away: f64, speed: f64) -> f32 {
  let aboard = HUM_AT_REST + HUM_OF_SPEED * part_of_top(speed);
  (aboard * (1.0 - away / HUM_REACH).max(0.0)) as f32
}

/// The loudness of the wind aboard a ship that makes `speed` blocks a tick,
/// under the open sky or not.
fn wind_level(open: bool, speed: f64) -> f32 {
  let full = if open { WIND_ON_DECK } else { WIND_INSIDE };
  (full * part_of_top(speed)) as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use haiku_content::{BlockStateId, Content};
  use haiku_core::{DimensionHeights, DimensionId, Rng};
  use haiku_gen::{CellBox, Generator};
  use haiku_world::{Chunk, ChunkStatus};

  use super::super::stronghold_fixture::{open, scratch, stand, SEED};
  use super::*;

  /// The ticks in which `keep_look` goes once round all of its 1,327 cells.
  const ROUND: u32 = 21;

  /// The ship nearest to the origin in the End of the test world, but for
  /// those whose ids `skip` names.
  fn ship_but(skip: &[ChunkPos]) -> GreatShip {
    Generator::for_dimension(DimensionId::End, SEED, Content::get())
      .great_ship_nearest(0, 0, skip)
      .expect("ships lie within six groups of the origin")
  }

  /// Loads the dock chunks of `ship`, `Full` and empty but for the cells
  /// that change, which are as in a ship asleep. She is a ship of the older
  /// plan, with iron doors in her castle.
  fn moor(session: &mut Session, ship: &GreatShip) {
    for pos in ship.chunks().positions() {
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      chunk.status = ChunkStatus::Full;
      session.world.insert_chunk(chunk);
    }
    for change in all_cells() {
      write(session, ship, &change, false);
    }
  }

  /// A session, and in it the ship nearest to the origin, moored.
  fn moored(tag: &str) -> (Session, GreatShip) {
    let mut session = open(&scratch(tag));
    let ship = ship_but(&[]);
    moor(&mut session, &ship);
    (session, ship)
  }

  /// Every cell that a look decides: the changes and the iron doors.
  fn all_cells() -> Vec<ShipChange> {
    let mut out = ShipPlan::get().changes().to_vec();
    out.extend(cabin_door());
    out.extend(castle_doors());
    out
  }

  /// Writes the cell of `change` as in a ship awake or asleep.
  fn write(
    session: &mut Session,
    ship: &GreatShip,
    change: &ShipChange,
    awake: bool,
  ) {
    let state = ship.change_state(change, awake, Content::get());
    session
      .world
      .set_block(ship.dock_cell(change.cell), state, SetBlockFlags::RAW)
      .expect("the docks are loaded");
  }

  /// Whether the cell of `change` is as in a ship awake; it must be so or
  /// as in a ship asleep.
  fn is_awake(
    session: &Session,
    ship: &GreatShip,
    change: &ShipChange,
  ) -> bool {
    let c = Content::get();
    let now = session.world.block(ship.dock_cell(change.cell));
    let awake = now == Some(ship.change_state(change, true, c));
    let asleep = now == Some(ship.change_state(change, false, c));
    assert!(awake != asleep, "{change:?} is {now:?}");
    awake
  }

  /// Keeps the look of `ship` for one round.
  fn go_round(session: &mut Session, ship: &GreatShip, look: ShipLook) {
    for _ in 0..ROUND {
      session.keep_look(ship, look);
    }
  }

  #[test]
  fn r603_the_awakening_makes_each_change_once_and_at_most_76_in_a_tick() {
    let (mut session, ship) = moored("r603_once");
    let c = Content::get();
    let cells: Vec<(BlockPos, u32, BlockStateId, BlockStateId)> =
      ShipPlan::get()
        .changes()
        .iter()
        .map(|change| {
          let asleep = ship.change_state(change, false, c);
          let awake = ship.change_state(change, true, c);
          assert_ne!(asleep, awake, "{change:?}");
          (ship.dock_cell(change.cell), change.tick, asleep, awake)
        })
        .collect();
    assert_eq!(cells.len(), 1_313);
    let mut made = 0;
    for tick in 0..=LEAVES_AT {
      session.tick_awakening(&ship, tick);
      let mut now = 0;
      for &(at, due, asleep, awake) in &cells {
        let wanted = if due <= tick { awake } else { asleep };
        assert_eq!(session.world.block(at), Some(wanted), "tick {tick}");
        now += u32::from(due == tick);
      }
      assert!(now <= 76, "{now} at tick {tick}");
      made += now;
    }
    assert_eq!(made, 1_313);
  }

  #[test]
  fn r603_a_jump_of_the_clock_leaves_no_lamp_dark() {
    let (mut session, ship) = moored("r603_jump");
    session.tick_awakening(&ship, 40);
    session.tick_awakening(&ship, 330);
    go_round(&mut session, &ship, ShipLook::Waking(330));
    for change in ShipPlan::get().changes() {
      let awake = is_awake(&session, &ship, change);
      assert_eq!(awake, change.tick <= 330, "{change:?}");
    }
  }

  #[test]
  fn r603_every_mixture_of_looks_ends_right() {
    let (mut session, ship) = moored("r603_mixture");
    let mut rng = Rng::new(603);
    let looks = [
      ShipLook::Asleep,
      ShipLook::Waking(0),
      ShipLook::Waking(240),
      ShipLook::Waking(310),
      ShipLook::Awake,
      ShipLook::Docked,
    ];
    for look in looks {
      // Each cell for itself, so many a door has one half open.
      let mut opened: HashSet<(i32, i32)> = HashSet::new();
      for change in all_cells() {
        let awake = rng.below(2) == 1;
        write(&mut session, &ship, &change, awake);
        if awake && change.kind == ShipChangeKind::Door {
          opened.insert((change.cell[0], change.cell[2]));
        }
      }
      go_round(&mut session, &ship, look);
      let was_open = |change: &ShipChange| {
        change.kind == ShipChangeKind::Door
          && opened.contains(&(change.cell[0], change.cell[2]))
      };
      let castle = castle_doors();
      for change in ShipPlan::get().changes().iter().chain(&castle) {
        let wanted = look.has_woken(change.tick) || was_open(change);
        let awake = is_awake(&session, &ship, change);
        assert_eq!(awake, wanted, "{change:?} in {look:?}");
      }
      for half in cabin_door() {
        let wanted = look == ShipLook::Docked || was_open(&half);
        let awake = is_awake(&session, &ship, &half);
        assert_eq!(awake, wanted, "the cabin in {look:?}");
      }
    }
  }

  #[test]
  fn r603_doors_stay_open_and_the_cabin_opens_at_the_quay_alone() {
    let (mut session, ship) = moored("r603_doors");
    let open_doors = |session: &Session| {
      let open = |half: &&ShipChange| is_awake(session, &ship, half);
      let castle = castle_doors().iter().filter(open).count();
      (castle, cabin_door().iter().filter(open).count())
    };
    let story = [
      (ShipLook::Asleep, (0, 0)),
      (ShipLook::Waking(239), (0, 0)),
      (ShipLook::Waking(240), (12, 0)),
      (ShipLook::Awake, (12, 0)),
      (ShipLook::Docked, (12, 2)),
      (ShipLook::Asleep, (12, 2)),
    ];
    for (look, wanted) in story {
      go_round(&mut session, &ship, look);
      assert_eq!(open_doors(&session), wanted, "{look:?}");
    }
    // Everything else sleeps again.
    for change in ShipPlan::get().changes() {
      assert!(!is_awake(&session, &ship, change), "{change:?}");
    }
  }

  #[test]
  fn r603_gate_and_cloth_do_not_close_on_a_body() {
    let (mut session, ship) = moored("r603_gate");
    let gate = ship.dock_cell(ShipPlan::GATE);
    stand(&mut session, block_feet(gate));
    session.tick_awakening(&ship, 520);
    assert_eq!(due_at(520).len(), 7, "the gate alone");
    for change in due_at(520) {
      let shut = is_awake(&session, &ship, change);
      assert_eq!(shut, change.cell != ShipPlan::GATE, "{change:?}");
    }
    let cloth = due_at(306)
      .iter()
      .find(|change| change.kind == ShipChangeKind::Sail)
      .expect("the sails begin to fall at tick 306");
    let at = block_centre(ship.dock_cell(cloth.cell));
    let pearl = session.entities.shoot_pearl(at, Vec3::ZERO);
    go_round(&mut session, &ship, ShipLook::Awake);
    for change in ShipPlan::get().changes() {
      let waits = change.cell == ShipPlan::GATE || change.cell == cloth.cell;
      let awake = is_awake(&session, &ship, change);
      assert_eq!(awake, !waits, "{change:?}");
    }
    // Both are free, and close.
    stand(&mut session, block_feet(gate.add(0, 30, 0)));
    session.entities.remove(pearl).expect("the pearl flies");
    go_round(&mut session, &ship, ShipLook::Awake);
    for change in ShipPlan::get().changes() {
      assert!(is_awake(&session, &ship, change), "{change:?}");
    }
  }

  #[test]
  fn r618_a_cabin_that_was_opened_under_way_stays_open_at_her_pier() {
    let (mut session, ship) = moored("r618_cabin");
    go_round(&mut session, &ship, ShipLook::Awake);
    for half in cabin_door() {
      assert!(!is_awake(&session, &ship, &half), "it is locked under way");
    }
    session.open_cabin(&ship);
    for look in [ShipLook::Awake, ShipLook::Asleep] {
      go_round(&mut session, &ship, look);
      for half in cabin_door() {
        assert!(is_awake(&session, &ship, &half), "{look:?}: it is open");
      }
    }
    // Where her docks are not loaded nothing happens.
    let other = ship_but(&[ship.id()]);
    session.open_cabin(&other);
  }

  #[test]
  fn r603_a_chunk_that_comes_late_is_made_to_agree() {
    let (mut session, ship) = moored("r603_late");
    let late = ship.dock_cell(due_at(40)[0].cell).chunk();
    let set = |session: &mut Session, status: ChunkStatus| {
      let chunk = session.world.chunk_mut(late).expect("it is loaded");
      chunk.status = status;
    };
    set(&mut session, ChunkStatus::Decorated);
    for tick in 0..=LEAVES_AT {
      session.tick_awakening(&ship, tick);
    }
    for change in ShipPlan::get().changes() {
      let there = ship.dock_cell(change.cell).chunk() != late;
      assert_eq!(is_awake(&session, &ship, change), there, "{change:?}");
    }
    set(&mut session, ChunkStatus::Full);
    go_round(&mut session, &ship, ShipLook::Awake);
    for change in ShipPlan::get().changes() {
      assert!(is_awake(&session, &ship, change), "{change:?}");
    }
  }

  #[test]
  fn r603_two_ships_are_kept_side_by_side() {
    let (mut session, one) = moored("r603_two");
    let two = ship_but(&[one.id()]);
    moor(&mut session, &two);
    for _ in 0..ROUND {
      session.keep_look(&one, ShipLook::Awake);
      session.keep_look(&two, ShipLook::Waking(200));
    }
    for change in ShipPlan::get().changes() {
      assert!(is_awake(&session, &one, change), "{change:?}");
      let awake = is_awake(&session, &two, change);
      assert_eq!(awake, change.tick <= 200, "{change:?}");
    }
  }

  #[test]
  fn r603_no_sound_of_the_awakening_starts_twice() {
    let ship = ship_but(&[]);
    let mut session = open(&scratch("r603_sounds"));
    for tick in 0..=LEAVES_AT {
      for _ in 0..3 {
        session.tick_awakening(&ship, tick);
      }
    }
    // 23 of the table, since no iron door is there (R632), 18 clicks of the
    // vein, 4 + 6 + 4 + 4 of the sails.
    assert_eq!(session.sound_count, 59);
    // Told to wake anew, she wakes anew: 18 clicks and the first beat.
    for tick in 0..=180 {
      session.tick_awakening(&ship, tick);
    }
    assert_eq!(session.sound_count, 78);
    // What was jumped over is left out, and so is what the jump lands on.
    session.tick_awakening(&ship, 240);
    assert_eq!(session.sound_count, 78);
    for tick in 241..=250 {
      session.tick_awakening(&ship, tick);
    }
    assert_eq!(session.sound_count, 79, "the beat of tick 250");
    // So it is after a load, whose first tick was heard before the save.
    let mut again = open(&scratch("r603_sounds_again"));
    again.tick_awakening(&ship, 250);
    assert_eq!(again.sound_count, 0);
    for tick in 251..=260 {
      again.tick_awakening(&ship, tick);
    }
    assert_eq!(again.sound_count, 1, "the voice of tick 260");
  }

  #[test]
  fn r632_a_ship_of_the_older_plan_opens_her_iron_doors_as_before() {
    let (mut session, ship) = moored("r632_old");
    let doors_open = |session: &Session| {
      let open = |half: &&ShipChange| is_awake(session, &ship, half);
      castle_doors().iter().filter(open).count()
    };
    session.tick_awakening(&ship, CASTLE_OPENS - 1);
    assert_eq!((doors_open(&session), session.sound_count), (0, 0));
    session.tick_awakening(&ship, CASTLE_OPENS);
    assert_eq!(doors_open(&session), 12);
    assert_eq!(session.sound_count, 3, "two walls, and a click of the vein");
    // Where a ship has something else in their place it is left alone.
    let gone = ship.dock_cell(castle_doors()[0].cell);
    session
      .world
      .set_block(gone, BlockStateId::AIR, SetBlockFlags::RAW)
      .expect("the docks are loaded");
    go_round(&mut session, &ship, ShipLook::Awake);
    assert_eq!(session.world.block(gone), Some(BlockStateId::AIR));
  }

  #[test]
  fn r603_the_leaving_and_the_horn_are_heard_once() {
    let ship = ship_but(&[]);
    let mut session = open(&scratch("r603_leaving"));
    session.tick_awakening(&ship, LEAVES_AT - 1);
    assert_eq!(session.sound_count, 0);
    // Land that is late slows her clock: each tick comes twice.
    for tick in 0..=1_100 {
      for _ in 0..2 {
        session.tick_ship_sounds(Some((&ship, tick, 2_000, 1.5)));
      }
      let wanted = if tick < 1_000 { 1 } else { 2 };
      assert_eq!(session.sound_count, wanted, "tick {tick}");
    }
    // The scene may play its last tick itself.
    let mut session = open(&scratch("r603_leaving_again"));
    session.tick_awakening(&ship, LEAVES_AT - 1);
    session.tick_awakening(&ship, LEAVES_AT);
    assert_eq!(session.sound_count, 1);
    session.tick_ship_sounds(Some((&ship, 0, 2_000, 0.0)));
    assert_eq!(session.sound_count, 1);
    // A load at half way does not blow the horn, nor does the screen of
    // the load.
    session.curtain = true;
    session.tick_ship_sounds(Some((&ship, 999, 2_000, 1.5)));
    session.curtain = false;
    session.tick_ship_sounds(Some((&ship, 1_000, 2_000, 1.5)));
    assert_eq!(session.sound_count, 1);
  }

  #[test]
  fn r603_a_sound_of_a_cell_is_heard_where_the_cell_changes() {
    for tick in 0..=LEAVES_AT {
      let changing = |kind: ShipChangeKind| {
        let due = due_at(tick).iter().filter(move |c| c.kind == kind);
        due.map(|c| c.cell)
      };
      for (sound, cell) in cues(tick) {
        let Some(at) = cell else {
          let voice = [
            Sound::Heartbeat,
            Sound::LightReturns,
            Sound::Reveal,
            Sound::Horn,
            Sound::ShipLeaves,
          ];
          assert!(voice.contains(&sound), "{sound:?} has no place");
          continue;
        };
        let right = match sound {
          // The two lines of the second branch run on either side of it.
          Sound::VeinClick => changing(ShipChangeKind::Lamp)
            .any(|c| c[0] == at[0] && c[1] == at[1]),
          Sound::Chime => changing(ShipChangeKind::Lamp).any(|c| c == at),
          // Those of an older ship, which the plan does not name (R632).
          Sound::IronDoor => {
            let mut doors = castle_doors().into_iter();
            doors.any(|c| c.tick == tick && c.cell == at)
          }
          Sound::SailFalls => {
            changing(ShipChangeKind::Sail).any(|c| c[0] == at[0])
          }
          Sound::MooringParts => at == ShipPlan::GATE,
          _ => false,
        };
        assert!(right, "{sound:?} at tick {tick} in {at:?}");
      }
    }
  }

  #[test]
  fn r603_hum_and_wind_go_by_her_speed_and_by_the_distance() {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
    assert!(near(hum_level(0.0, 0.0), 0.25));
    assert!(near(hum_level(0.0, 1.5), 0.8));
    assert!(near(hum_level(0.0, 9.0), 0.8), "no louder than that");
    assert!(near(hum_level(32.0, 1.5), 0.4));
    assert_eq!(hum_level(64.0, 1.5), 0.0);
    assert_eq!(hum_level(1.0e6, 1.5), 0.0);
    assert!(near(wind_level(true, 1.5), 0.5));
    assert!(near(wind_level(false, 1.5), 0.2));
    assert_eq!(wind_level(true, 0.0), 0.0);
    let hull = CellBox::new([0, 0, 0], [9, 9, 9]);
    assert_eq!(distance_to(&hull, Vec3::new(5.0, 10.0, 0.0)), 0.0);
    assert_eq!(distance_to(&hull, Vec3::new(13.0, 5.0, 5.0)), 3.0);
    assert_eq!(distance_to(&hull, Vec3::new(-3.0, 14.0, 5.0)), 5.0);
  }

  #[test]
  fn r603_the_ship_blows_as_a_glide_does_and_a_pause_holds_both_loops() {
    let mut session = open(&scratch("r603_wind"));
    session.ship_scene.wind = 0.5;
    for _ in 0..7 {
      session.play_wind();
    }
    assert_eq!(session.wind, 0.5, "the wind over the deck");
    for _ in 0..13 {
      session.hum_toward(0.25);
    }
    assert_eq!(session.ship_scene.hum, 0.25);
    session.hush();
    assert_eq!((session.wind, session.ship_scene.hum), (0.0, 0.0));
    // The end of a journey takes both away by degrees.
    for _ in 0..7 {
      session.play_wind();
      session.hum_toward(0.25);
    }
    session.tick_ship_sounds(None);
    session.play_wind();
    assert!(session.wind > 0.4 && session.wind < 0.5);
    assert!(session.ship_scene.hum > 0.1);
    for _ in 0..10 {
      session.tick_ship_sounds(None);
      session.play_wind();
    }
    assert_eq!((session.wind, session.ship_scene.hum), (0.0, 0.0));
  }
}
